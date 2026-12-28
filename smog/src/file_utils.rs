//! Directory operations after the files were destroyed.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use crate::report::Report;

/// Persists the removal of the given entries, with one sync per directory.
pub fn sync_parents<'a>(paths: impl Iterator<Item = &'a Path>, report: &mut Report) {
  let parents: BTreeSet<&Path> = paths.filter_map(Path::parent).collect();
  for parent in parents {
    let parent = if parent.as_os_str().is_empty() {
      Path::new(".")
    } else {
      parent
    };
    if let Err(err) = File::open(parent).and_then(|dir| dir.sync_all()) {
      report.fail(parent, format!("cannot sync the directory: {err}"));
    }
  }
}

/// Removes directories in the given order (children first).
pub fn remove_directories(directories: &[PathBuf], report: &mut Report) {
  for dir in directories {
    match fs::remove_dir(dir) {
      Ok(()) => report.directories_removed += 1,
      // Something inside already failed and was reported; its parents cannot be removed either.
      Err(err) if err.kind() == io::ErrorKind::DirectoryNotEmpty && !report.success() => {}
      Err(err) => report.fail(dir, format!("cannot remove the directory: {err}")),
    }
  }
}
