//! Secure file destruction module.
//!
//! Implements:
//! - 4-pass default overwrite sequence
//! - Optional extra random passes
//! - fsync() after each pass
//! - Truncation before deletion
//! - Secure progressive renaming

pub mod engine;
pub mod patterns;
pub mod progress;

use std::fs;
use std::path::Path;

use self::engine::{overwrite_pass, secure_remove, truncate_file};
use self::patterns::{GUTMANN_PATTERNS, OverwritePattern};
use self::progress::{ProgressMode, ProgressReporter};

/// Securely overwrites and deletes a file.
pub fn shred_file(filepath: &str, app_name: &str) -> bool {
  shred_file_with_options(filepath, app_name, ShredOptions::default())
}

/// Options for shred.
#[derive(Debug, Clone)]
pub struct ShredOptions {
  /// Number of additional passes after the base pass set.
  pub extra_passes: u32,
  /// Use the default 4-pass pattern set.
  pub use_gutmann: bool,
  /// How progress should be rendered.
  pub progress_mode: ProgressMode,
}

impl Default for ShredOptions {
  fn default() -> Self {
    Self {
      extra_passes: 0,
      use_gutmann: true,
      progress_mode: ProgressMode::Standard,
    }
  }
}

impl ShredOptions {
  pub fn with_progress_mode(mut self, progress_mode: ProgressMode) -> Self {
    self.progress_mode = progress_mode;
    self
  }
}

/// Customizable version with options.
pub fn shred_file_with_options(filepath: &str, app_name: &str, options: ShredOptions) -> bool {
  let filename = Path::new(filepath)
    .file_name()
    .and_then(|n| n.to_str())
    .unwrap_or(filepath);

  let file_metadata = match fs::metadata(filepath) {
    Ok(meta) => meta,
    Err(_) => return false,
  };

  let file_size = file_metadata.len();

  if file_size == 0 {
    return fs::remove_file(filepath).is_ok();
  }

  let mut patterns = Vec::new();
  if options.use_gutmann {
    patterns.extend_from_slice(GUTMANN_PATTERNS);
  }
  if patterns.is_empty() {
    patterns.push(OverwritePattern::Random);
  }
  patterns.extend(std::iter::repeat_n(
    OverwritePattern::Random,
    options.extra_passes as usize,
  ));

  let total_bytes_to_process = file_size * (patterns.len() as u64 + 1);
  let file = match std::fs::OpenOptions::new().write(true).open(filepath) {
    Ok(f) => f,
    Err(_) => return false,
  };

  let progress = ProgressReporter::new(
    app_name,
    filename,
    total_bytes_to_process,
    options.progress_mode,
  );
  let mut bytes_processed = 0u64;

  for pattern in patterns {
    if overwrite_pass(&file, file_size, pattern, |written| {
      bytes_processed += written;
      progress.update(bytes_processed);
    })
    .is_err()
    {
      return false;
    }
  }

  if truncate_file(&file).is_err() {
    return false;
  }

  bytes_processed += file_size;
  progress.update(bytes_processed);
  progress.finish();

  drop(file);

  if secure_remove(Path::new(filepath)).is_ok() {
    return true;
  }

  fs::remove_file(filepath).is_ok()
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::Write;

  #[test]
  fn test_shred_empty_file() {
    use tempfile::NamedTempFile;

    let file = NamedTempFile::new().unwrap();
    let path = file.path().to_string_lossy().to_string();

    assert!(shred_file(&path, "test-app"));
    assert!(!Path::new(&path).exists());
  }

  #[test]
  fn test_shred_small_file() {
    use tempfile::NamedTempFile;

    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "secret data").unwrap();
    let path = file.path().to_string_lossy().to_string();

    assert!(shred_file_with_options(
      &path,
      "test-app",
      ShredOptions::default().with_progress_mode(ProgressMode::Silent),
    ));
    assert!(!Path::new(&path).exists());
  }

  #[test]
  fn test_shred_options_default() {
    let opts = ShredOptions::default();
    assert_eq!(opts.extra_passes, 0);
    assert!(opts.use_gutmann);
    assert_eq!(opts.progress_mode, ProgressMode::Standard);
  }
}
