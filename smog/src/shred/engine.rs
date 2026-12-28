//! Overwrite passes, verification and removal with an obfuscated name.

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::FileExt;
use std::path::Path;

use getrandom::fill as getrandom_fill;
use nix::errno::Errno;
use nix::fcntl::{AT_FDCWD, PosixFadviseAdvice, RenameFlags, posix_fadvise, renameat2};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::patterns::OverwritePattern;

const BLOCK_SIZE: usize = 1024 * 1024;

/// Dirty data is flushed at this interval, so progress follows the disk and not the page cache.
const FLUSH_INTERVAL: u64 = 256 * BLOCK_SIZE as u64;

const RENAME_ATTEMPTS: usize = 16;

fn random_error(err: getrandom::Error) -> io::Error {
  io::Error::other(format!("failed to generate random bytes: {err}"))
}

/// Data source of one pass.
pub enum PassData {
  Random { seed: [u8; 32], rng: Box<StdRng> },
  Byte(u8),
}

impl PassData {
  pub fn new(pattern: OverwritePattern) -> io::Result<Self> {
    Ok(match pattern {
      OverwritePattern::Byte(byte) => Self::Byte(byte),
      OverwritePattern::Random => {
        let mut seed = [0u8; 32];
        getrandom_fill(&mut seed).map_err(random_error)?;
        Self::random(seed)
      }
    })
  }

  fn random(seed: [u8; 32]) -> Self {
    Self::Random {
      seed,
      rng: Box::new(StdRng::from_seed(seed)),
    }
  }

  /// The same data from the beginning, to verify what the pass wrote.
  pub fn replay(&self) -> Self {
    match self {
      Self::Random { seed, .. } => Self::random(*seed),
      Self::Byte(byte) => Self::Byte(*byte),
    }
  }

  pub fn fill(&mut self, buffer: &mut [u8]) {
    match self {
      Self::Random { rng, .. } => rng.fill_bytes(buffer),
      Self::Byte(byte) => buffer.fill(*byte),
    }
  }
}

/// Sizes the reusable buffer for `size` bytes of data, up to one block.
pub fn prepare_buffer(buffer: &mut Vec<u8>, size: u64) {
  let wanted = usize::try_from(size).unwrap_or(BLOCK_SIZE).min(BLOCK_SIZE);
  if buffer.len() < wanted {
    buffer.resize(wanted, 0);
  }
}

/// Error returned by a progress callback when the user stops the operation.
pub fn stopped() -> io::Error {
  io::Error::new(
    io::ErrorKind::Interrupted,
    "stopped by the user; the operation is incomplete",
  )
}

/// Splits `size` bytes into (offset, length) chunks of at most `block` bytes.
fn chunks(size: u64, block: usize) -> impl Iterator<Item = (u64, usize)> {
  (0..size)
    .step_by(block.max(1))
    .map(move |offset| (offset, (size - offset).min(block as u64) as usize))
}

/// Overwrites `size` bytes from the start of the file and waits for them to reach the device.
///
/// An error of `on_chunk` stops the pass.
pub fn overwrite_pass(
  file: &File,
  size: u64,
  data: &mut PassData,
  buffer: &mut Vec<u8>,
  on_chunk: &mut dyn FnMut(u64) -> io::Result<()>,
) -> io::Result<()> {
  prepare_buffer(buffer, size);
  if matches!(data, PassData::Byte(_)) {
    data.fill(buffer);
  }

  for (offset, len) in chunks(size, buffer.len()) {
    let slice = &mut buffer[..len];
    if matches!(data, PassData::Random { .. }) {
      data.fill(slice);
    }
    file.write_all_at(slice, offset)?;

    let end = offset + len as u64;
    if end.is_multiple_of(FLUSH_INTERVAL) {
      file.sync_data()?;
    }
    on_chunk(len as u64)?;
  }

  file.sync_data()
}

/// Reads the file back and returns the offset of the first block that differs from `data`.
///
/// The page cache is dropped first; otherwise the comparison would only check memory.
pub fn find_mismatch(
  file: &File,
  size: u64,
  data: &mut PassData,
  buffer: &mut Vec<u8>,
  on_chunk: &mut dyn FnMut(u64) -> io::Result<()>,
) -> io::Result<Option<u64>> {
  posix_fadvise(file, 0, 0, PosixFadviseAdvice::POSIX_FADV_DONTNEED)?;
  prepare_buffer(buffer, size);
  let mut expected = vec![0u8; buffer.len()];

  for (offset, len) in chunks(size, buffer.len()) {
    data.fill(&mut expected[..len]);
    file.read_exact_at(&mut buffer[..len], offset)?;
    if buffer[..len] != expected[..len] {
      return Ok(Some(offset));
    }
    on_chunk(len as u64)?;
  }
  Ok(None)
}

/// Renames the file to a random name of the same length and removes it.
///
/// The rename never replaces an existing entry. When no free name is found or the filesystem
/// does not support the operation, the file is removed under its own name.
pub fn remove_obfuscated(path: &Path) -> io::Result<()> {
  let name_len = path.file_name().map_or(1, |name| name.len());

  for _ in 0..RENAME_ATTEMPTS {
    let candidate = path.with_file_name(random_name(name_len)?);
    match renameat2(
      AT_FDCWD,
      path,
      AT_FDCWD,
      &candidate,
      RenameFlags::RENAME_NOREPLACE,
    ) {
      Ok(()) => return fs::remove_file(&candidate),
      Err(Errno::EEXIST) => {}
      Err(_) => break,
    }
  }
  fs::remove_file(path)
}

fn random_name(len: usize) -> io::Result<String> {
  const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
  let mut bytes = vec![0u8; len];
  getrandom_fill(&mut bytes).map_err(random_error)?;
  Ok(
    bytes
      .iter()
      .map(|byte| CHARS[usize::from(*byte) % CHARS.len()] as char)
      .collect(),
  )
}

#[cfg(test)]
mod tests {
  use super::*;
  use tempfile::{NamedTempFile, tempdir};

  #[test]
  fn passes_cover_the_whole_file_and_verify() {
    let size = BLOCK_SIZE as u64 + 4097;
    let temp = NamedTempFile::new().unwrap();
    temp.as_file().set_len(size).unwrap();
    let mut buffer = Vec::new();

    for pattern in [OverwritePattern::Byte(0x55), OverwritePattern::Random] {
      let mut data = PassData::new(pattern).unwrap();
      let mut again = data.replay();
      let mut written = 0;
      overwrite_pass(temp.as_file(), size, &mut data, &mut buffer, &mut |n| {
        written += n;
        Ok(())
      })
      .unwrap();
      assert_eq!(written, size);
      assert_eq!(temp.as_file().metadata().unwrap().len(), size);
      assert_eq!(
        find_mismatch(temp.as_file(), size, &mut again, &mut buffer, &mut |_| Ok(
          ()
        ))
        .unwrap(),
        None
      );
    }
  }

  #[test]
  fn an_error_of_the_callback_stops_the_pass() {
    let size = BLOCK_SIZE as u64 * 4;
    let temp = NamedTempFile::new().unwrap();
    let mut data = PassData::new(OverwritePattern::Byte(1)).unwrap();
    let mut written = 0;
    let result = overwrite_pass(temp.as_file(), size, &mut data, &mut Vec::new(), &mut |n| {
      written += n;
      if written < size / 2 {
        Ok(())
      } else {
        Err(stopped())
      }
    });
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
    assert_eq!(temp.as_file().metadata().unwrap().len(), size / 2);
  }

  #[test]
  fn verification_finds_a_changed_byte() {
    let size = BLOCK_SIZE as u64 * 2;
    let temp = NamedTempFile::new().unwrap();
    let mut buffer = Vec::new();
    let mut data = PassData::new(OverwritePattern::Random).unwrap();
    let mut again = data.replay();
    overwrite_pass(
      temp.as_file(),
      size,
      &mut data,
      &mut buffer,
      &mut |_| Ok(()),
    )
    .unwrap();

    let position = BLOCK_SIZE as u64 + 10;
    let mut byte = [0u8; 1];
    temp.as_file().read_exact_at(&mut byte, position).unwrap();
    temp.as_file().write_all_at(&[!byte[0]], position).unwrap();

    let found = find_mismatch(temp.as_file(), size, &mut again, &mut buffer, &mut |_| {
      Ok(())
    })
    .unwrap();
    assert_eq!(found, Some(BLOCK_SIZE as u64));
  }

  #[test]
  fn removal_never_replaces_a_neighbor() {
    let dir = tempdir().unwrap();
    // Every one-character name is taken, so any rename would hit a neighbor.
    let names: Vec<String> = ('a'..='z')
      .chain('0'..='9')
      .map(|c| c.to_string())
      .collect();
    for name in &names {
      fs::write(dir.path().join(name), name).unwrap();
    }
    let target = dir.path().join("Z");
    fs::write(&target, "target").unwrap();

    remove_obfuscated(&target).unwrap();

    assert!(!target.exists());
    for name in &names {
      assert_eq!(&fs::read_to_string(dir.path().join(name)).unwrap(), name);
    }
  }
}
