//! Secure destruction of one regular file.

pub mod engine;
pub mod patterns;
pub mod progress;

use std::fmt;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

use self::engine::{PassData, find_mismatch, overwrite_pass, remove_obfuscated};
use crate::targets::FileTarget;

/// Larger preferred I/O sizes (network and pooled filesystems) are not allocation units, so the
/// file is not extended to them.
const MAX_SLACK_BLOCK: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy)]
pub struct ShredOptions {
  /// Exact number of overwrite passes.
  pub passes: u32,
  /// Read the last pass back and compare it.
  pub verify: bool,
  /// Give the owner write permission when the file is read-only.
  pub force: bool,
  /// Overwrite only: do not truncate, rename or remove.
  pub keep: bool,
}

#[derive(Debug)]
pub enum ShredError {
  /// The path no longer points to the file found by the scan.
  Changed,
  Mismatch(u64),
  Io(&'static str, io::Error),
}

impl fmt::Display for ShredError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Changed => write!(f, "file was replaced after the scan; it was not touched"),
      Self::Mismatch(offset) => {
        write!(
          f,
          "verification failed near byte {offset}; the file was not removed"
        )
      }
      Self::Io(action, err) => write!(f, "{action}: {err}"),
    }
  }
}

fn io_error(action: &'static str) -> impl Fn(io::Error) -> ShredError {
  move |err| ShredError::Io(action, err)
}

fn same_file(target: &FileTarget, meta: &fs::Metadata) -> bool {
  meta.is_file() && meta.dev() == target.dev && meta.ino() == target.ino
}

/// Opens the target without following a symlink that may have replaced it.
fn open_target(path: &Path, read: bool) -> io::Result<File> {
  OpenOptions::new()
    .read(read)
    .write(true)
    .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
    .open(path)
}

/// Adds read and write permission for the owner and returns the previous mode.
fn unlock(target: &FileTarget) -> Result<u32, ShredError> {
  let handle = OpenOptions::new()
    .read(true)
    .custom_flags(libc::O_PATH | libc::O_NOFOLLOW)
    .open(&target.path)
    .map_err(io_error("cannot open"))?;
  let meta = handle.metadata().map_err(io_error("cannot inspect"))?;
  if !same_file(target, &meta) {
    return Err(ShredError::Changed);
  }
  let mode = meta.permissions().mode() & 0o7777;
  // Going through the descriptor changes the inode just checked, even if the path is replaced.
  let link = format!("/proc/self/fd/{}", handle.as_raw_fd());
  fs::set_permissions(link, Permissions::from_mode(mode | 0o600))
    .map_err(io_error("cannot change permissions"))?;
  Ok(mode)
}

/// Bytes to overwrite: the content plus the unused tail of its last block.
fn size_with_slack(meta: &fs::Metadata) -> u64 {
  let block = meta.blksize();
  if block == 0 || block > MAX_SLACK_BLOCK {
    return meta.len();
  }
  meta.len().next_multiple_of(block)
}

/// Number of bytes reported through `on_chunk` for a target.
pub fn work_size(len: u64, passes: u32) -> u64 {
  len.saturating_mul(u64::from(passes))
}

/// Overwrites the file and, unless `keep` is set, removes it.
///
/// The caller must sync the parent directory after removing a batch of files.
pub fn shred_file(
  target: &FileTarget,
  options: &ShredOptions,
  buffer: &mut Vec<u8>,
  on_chunk: &mut dyn FnMut(u64) -> io::Result<()>,
) -> Result<(), ShredError> {
  let mut previous_mode = None;
  let file = match open_target(&target.path, options.verify) {
    Err(err) if err.kind() == io::ErrorKind::PermissionDenied && options.force => {
      previous_mode = Some(unlock(target)?);
      open_target(&target.path, options.verify)
    }
    Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
      return Err(ShredError::Io("cannot open for writing (see --force)", err));
    }
    other => other,
  }
  .map_err(io_error("cannot open for writing"))?;

  let meta = file.metadata().map_err(io_error("cannot inspect"))?;
  if !same_file(target, &meta) {
    return Err(ShredError::Changed);
  }

  let result = overwrite(&file, &meta, options, buffer, on_chunk);
  if options.keep {
    // The tail past the original size was only extended to cover the slack.
    let restored = file.set_len(meta.len()).and_then(|()| match previous_mode {
      Some(mode) => file.set_permissions(Permissions::from_mode(mode)),
      None => Ok(()),
    });
    result?;
    restored.map_err(io_error(
      "overwritten, but cannot restore size or permissions",
    ))?;
    return file.sync_all().map_err(io_error("cannot sync"));
  }
  result?;

  file
    .set_len(0)
    .map_err(io_error("overwritten, but cannot truncate"))?;
  let current = fs::symlink_metadata(&target.path).map_err(io_error("cannot inspect"))?;
  if !same_file(target, &current) {
    return Err(ShredError::Changed);
  }
  drop(file);
  remove_obfuscated(&target.path).map_err(io_error("overwritten, but cannot remove"))
}

fn overwrite(
  file: &File,
  meta: &fs::Metadata,
  options: &ShredOptions,
  buffer: &mut Vec<u8>,
  on_chunk: &mut dyn FnMut(u64) -> io::Result<()>,
) -> Result<(), ShredError> {
  if meta.len() == 0 {
    return Ok(());
  }
  let size = size_with_slack(meta);
  let mut last = None;
  for pattern in patterns::sequence(options.passes) {
    let mut data = PassData::new(pattern).map_err(io_error("cannot overwrite"))?;
    last = options.verify.then(|| data.replay());
    overwrite_pass(file, size, &mut data, buffer, on_chunk)
      .map_err(io_error("cannot overwrite"))?;
  }

  if let Some(mut data) = last
    && let Some(offset) = find_mismatch(file, size, &mut data, buffer, &mut |_| Ok(()))
      .map_err(io_error("cannot verify"))?
  {
    return Err(ShredError::Mismatch(offset));
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::symlink;
  use tempfile::tempdir;

  const OPTIONS: ShredOptions = ShredOptions {
    passes: 3,
    verify: true,
    force: false,
    keep: false,
  };

  fn target(path: &Path) -> FileTarget {
    FileTarget::new(path.to_path_buf(), &fs::symlink_metadata(path).unwrap())
  }

  fn shred(target: &FileTarget, options: ShredOptions) -> Result<(), ShredError> {
    shred_file(target, &options, &mut Vec::new(), &mut |_| Ok(()))
  }

  #[test]
  fn removes_empty_and_small_files() {
    let dir = tempdir().unwrap();
    for content in ["", "secret"] {
      let path = dir.path().join("file");
      fs::write(&path, content).unwrap();
      shred(&target(&path), OPTIONS).unwrap();
      assert!(!path.exists());
    }
  }

  #[test]
  fn keep_preserves_size_and_replaces_content() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("file");
    let content = vec![7u8; 5000];
    fs::write(&path, &content).unwrap();
    shred(
      &target(&path),
      ShredOptions {
        keep: true,
        ..OPTIONS
      },
    )
    .unwrap();
    let after = fs::read(&path).unwrap();
    assert_eq!(after.len(), content.len());
    assert_ne!(after, content);
  }

  #[test]
  fn read_only_file_needs_force() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("file");
    fs::write(&path, "secret").unwrap();
    fs::set_permissions(&path, Permissions::from_mode(0o400)).unwrap();

    assert!(shred(&target(&path), OPTIONS).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "secret");

    shred(
      &target(&path),
      ShredOptions {
        force: true,
        keep: true,
        ..OPTIONS
      },
    )
    .unwrap();
    assert_eq!(
      fs::metadata(&path).unwrap().permissions().mode() & 0o777,
      0o400
    );

    shred(
      &target(&path),
      ShredOptions {
        force: true,
        ..OPTIONS
      },
    )
    .unwrap();
    assert!(!path.exists());
  }

  #[test]
  fn file_replaced_after_the_scan_is_not_touched() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("file");
    let other = dir.path().join("other");
    fs::write(&path, "old").unwrap();
    fs::write(&other, "precious").unwrap();
    let scanned = target(&path);

    fs::remove_file(&path).unwrap();
    symlink(&other, &path).unwrap();
    assert!(shred(&scanned, OPTIONS).is_err());

    fs::remove_file(&path).unwrap();
    fs::hard_link(&other, &path).unwrap();
    assert!(matches!(shred(&scanned, OPTIONS), Err(ShredError::Changed)));
    assert_eq!(fs::read_to_string(&other).unwrap(), "precious");
  }
}
