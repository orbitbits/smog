//! Free space wipe: fills the filesystem with random data and releases it.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::path::Path;

use nix::sys::statvfs::statvfs;

use crate::gui::Handle;
use crate::output::printable;
use crate::report::Report;
use crate::shred::engine::{PassData, overwrite_pass, prepare_buffer};
use crate::shred::patterns::{OverwritePattern, sequence};
use crate::shred::progress::Progress;

const CHUNK: usize = 1024 * 1024;
const MIN_CHUNK: usize = 512;

/// Bytes an unprivileged user can still allocate.
fn available(dir: &Path) -> io::Result<u64> {
  let stat = statvfs(dir)?;
  Ok(stat.blocks_available() * stat.fragment_size())
}

/// Opens a file without a name. The kernel frees it when the process ends, even if killed.
fn open_unnamed(dir: &Path) -> io::Result<File> {
  let unnamed = OpenOptions::new()
    .write(true)
    .custom_flags(libc::O_TMPFILE)
    .mode(0o600)
    .open(dir);
  match unnamed {
    Err(err) if matches!(err.raw_os_error(), Some(libc::EOPNOTSUPP | libc::EISDIR)) => {}
    other => return other,
  }

  // Filesystems without O_TMPFILE (FAT, exFAT): remove the name right after creating the file.
  let mut id = [0u8; 8];
  getrandom::fill(&mut id).map_err(|err| io::Error::other(err.to_string()))?;
  let path = dir.join(format!(".smog-{:016x}", u64::from_ne_bytes(id)));
  let file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .mode(0o600)
    .open(&path)?;
  fs::remove_file(&path)?;
  Ok(file)
}

/// Fills `dir` until the filesystem is full or `limit` bytes are written.
/// Returns the files with their sizes, still open so the space stays allocated.
fn fill(
  dir: &Path,
  limit: u64,
  on_chunk: &mut dyn FnMut(u64) -> io::Result<()>,
) -> io::Result<Vec<(File, u64)>> {
  let mut files = Vec::new();
  let mut data = PassData::new(OverwritePattern::Random)?;
  let mut buffer = Vec::new();
  prepare_buffer(&mut buffer, CHUNK as u64);
  let mut total = 0u64;
  let mut full = false;

  while !full && total < limit {
    let file = match open_unnamed(dir) {
      Ok(file) => file,
      // No room left for another file: the space is as full as it gets.
      Err(err) if is_full(&err) && !files.is_empty() => break,
      Err(err) => return Err(err),
    };
    let mut size = 0u64;
    let mut chunk = CHUNK;
    while total < limit {
      let len = (limit - total).min(chunk as u64) as usize;
      data.fill(&mut buffer[..len]);
      match file.write_at(&buffer[..len], size) {
        Ok(written) if written > 0 => {
          size += written as u64;
          total += written as u64;
          on_chunk(written as u64)?;
        }
        Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
        // Largest file of this filesystem (4 GiB on FAT32): continue in another one.
        Err(err) if err.raw_os_error() == Some(libc::EFBIG) && size > 0 => break,
        Err(err) if !is_full(&err) => return Err(err),
        // Full: smaller writes use the last blocks.
        _ if chunk > MIN_CHUNK => chunk /= 2,
        _ => {
          full = true;
          break;
        }
      }
    }
    match file.sync_data() {
      Err(err) if !is_full(&err) => return Err(err),
      _ => files.push((file, size)),
    }
  }
  Ok(files)
}

fn is_full(err: &io::Error) -> bool {
  matches!(err.raw_os_error(), Some(libc::ENOSPC | libc::EDQUOT))
}

pub fn wipe(dir: &Path, passes: u32, dry_run: bool, window: Option<&Handle>, report: &mut Report) {
  wipe_up_to(dir, passes, dry_run, u64::MAX, window, report);
}

fn wipe_up_to(
  dir: &Path,
  passes: u32,
  dry_run: bool,
  limit: u64,
  window: Option<&Handle>,
  report: &mut Report,
) {
  if !dir.is_dir() {
    return report.fail(dir, "not a directory");
  }
  let free = match available(dir) {
    Ok(free) => free.min(limit),
    Err(err) => return report.fail(dir, err),
  };
  report.warn(
    "Free space wipe does not reach blocks reserved for root, metadata, unused space inside \
     existing files or spare blocks of an SSD.",
  );
  if dry_run {
    return report.process(dir, free);
  }
  report.warn("The filesystem stays full until the end; other programs may fail to write.");

  let mut progress = Progress::new(
    window,
    printable(dir),
    free.saturating_mul(u64::from(passes)),
  );
  let mut advance = |bytes| progress.advance(bytes);
  let result = fill(dir, limit, &mut advance).and_then(|files| {
    let mut buffer = Vec::new();
    // Filling was the first pass; the others reuse the blocks already allocated.
    for pattern in sequence(passes).skip(1) {
      for (file, size) in &files {
        overwrite_pass(
          file,
          *size,
          &mut PassData::new(pattern)?,
          &mut buffer,
          &mut advance,
        )?;
      }
    }
    Ok(files.iter().map(|(_, size)| size).sum())
  });

  progress.end(&result);
  match result {
    Ok(bytes) => report.process(dir, bytes),
    Err(err) => report.fail_io(dir, &err),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn fills_up_to_the_limit_and_leaves_nothing_behind() {
    let dir = tempfile::tempdir().unwrap();
    let limit = CHUNK as u64 * 2 + 100;
    let mut report = Report::default();
    wipe_up_to(dir.path(), 2, false, limit, None, &mut report);
    assert!(report.success());
    assert_eq!(report.bytes(), limit);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
  }

  #[test]
  fn missing_directory_is_a_failure() {
    let mut report = Report::default();
    wipe_up_to(Path::new("/nonexistent"), 1, true, 0, None, &mut report);
    assert!(!report.success());
  }
}
