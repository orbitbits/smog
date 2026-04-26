use std::fs;
use std::path::Path;

// File utilities for secure file destruction
// Uses the modularized shred module for all file deletion operations

/// Wrapper for shred_file using the new modularized shred system
/// The iterations parameter is ignored since we use the Gutmann 4-pass pattern
#[allow(dead_code)]
pub fn shred_file(filepath: &str, _iterations: &str) -> bool {
  use crate::config::APP_NAME;
  crate::shred::shred_file(filepath, APP_NAME)
}

/// Delete empty directories recursively from bottom-up
///
/// # Arguments
/// * `directory` - Path to directory to clean
/// * `keep_root` - Whether the root directory itself should be preserved
///
/// # Returns
/// `true` if successful, `false` otherwise
pub fn delete_folders_empty(directory: &Path, keep_root: bool) -> bool {
  if !directory.exists() {
    return true;
  }

  // Collect directories in bottom-up order
  let mut dirs_to_delete = Vec::new();
  collect_dirs_bottom_up(directory, &mut dirs_to_delete);

  let mut result = true;

  // Process each directory for deletion
  for dir in dirs_to_delete {
    if keep_root && dir == directory {
      continue;
    }

    if fs::remove_dir(&dir).is_err() {
      result = false;
    }
  }

  result
}

/// Recursively collect directories in bottom-up order
/// This includes dotfiles and hidden directories
fn collect_dirs_bottom_up(dir: &Path, result: &mut Vec<std::path::PathBuf>) {
  if let Ok(entries) = fs::read_dir(dir) {
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
      let path = entry.path();
      if path.is_dir() {
        subdirs.push(path);
      }
    }
    // Recurse into subdirectories first (bottom-up)
    for subdir in subdirs {
      collect_dirs_bottom_up(&subdir, result);
    }
  }
  // Add this directory (after all subdirectories)
  result.push(dir.to_path_buf());
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_delete_folders_empty_returns_true() {
    assert!(delete_folders_empty(Path::new("/nonexistent/path"), false));
  }
}
