//! Resolution of command line targets into files, links, directories and devices.
//!
//! Nothing here follows a symbolic link: a link is an entry to be removed, never a way to reach
//! data that was not asked for.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs::{self, Metadata};
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};

use glob::{MatchOptions, glob_with};
use walkdir::WalkDir;

use crate::mounts::Mount;
use crate::report::Report;

/// Regular file identified by inode, so a later replacement of the path is detected.
#[derive(Debug, Clone)]
pub struct FileTarget {
  pub path: PathBuf,
  pub len: u64,
  pub dev: u64,
  pub ino: u64,
  pub links: u64,
}

impl FileTarget {
  pub fn new(path: PathBuf, meta: &Metadata) -> Self {
    Self {
      path,
      len: meta.len(),
      dev: meta.dev(),
      ino: meta.ino(),
      links: meta.nlink(),
    }
  }
}

#[derive(Debug, Default)]
pub struct Targets {
  pub files: Vec<FileTarget>,
  /// Symbolic links, FIFOs and sockets: removed without touching any content.
  pub links: Vec<PathBuf>,
  /// Directories, children before parents.
  pub directories: Vec<PathBuf>,
  pub devices: Vec<PathBuf>,
}

impl Targets {
  pub fn is_empty(&self) -> bool {
    self.files.is_empty()
      && self.links.is_empty()
      && self.directories.is_empty()
      && self.devices.is_empty()
  }
}

/// Collects targets without repeating an entry reached by two paths.
pub struct Collector<'a> {
  targets: Targets,
  report: &'a mut Report,
  mount_points: HashSet<PathBuf>,
  homes: Vec<PathBuf>,
  seen: HashSet<PathBuf>,
  parents: HashMap<PathBuf, PathBuf>,
}

impl<'a> Collector<'a> {
  pub fn new(mounts: &[Mount], homes: Vec<PathBuf>, report: &'a mut Report) -> Self {
    Self {
      targets: Targets::default(),
      report,
      mount_points: mounts
        .iter()
        .map(|mount| mount.mount_point.clone())
        .collect(),
      homes: homes
        .into_iter()
        .filter_map(|home| fs::canonicalize(home).ok())
        .collect(),
      seen: HashSet::new(),
      parents: HashMap::new(),
    }
  }

  pub fn finish(self) -> Targets {
    self.targets
  }

  /// Adds a command line argument: an existing path or a glob pattern.
  pub fn add_input(&mut self, input: &OsStr) {
    let path = Path::new(input);
    match fs::symlink_metadata(path) {
      Ok(_) => return self.add_path(path),
      Err(err) if !is_glob_pattern(input) => return self.report.fail(path, err),
      Err(_) => {}
    }
    let Some(input) = input.to_str() else {
      return self.report.fail(path, "glob patterns must be valid UTF-8");
    };

    // Same rule as the shell: `*` does not match hidden files.
    let options = MatchOptions {
      require_literal_leading_dot: true,
      ..MatchOptions::new()
    };
    let matches = match glob_with(input, options) {
      Ok(matches) => matches,
      Err(err) => {
        return self
          .report
          .fail(path, format!("invalid glob pattern: {err}"));
      }
    };
    let mut found = false;
    for entry in matches {
      found = true;
      match entry {
        Ok(path) => self.add_path(&path),
        Err(err) => self.report.fail(err.path(), err.error()),
      }
    }
    if !found {
      self.report.fail(path, "no files match the pattern");
    }
  }

  pub fn add_path(&mut self, path: &Path) {
    // `link/` and `link/.` reach the destination of a link; the components do not.
    let mut path: PathBuf = path.components().collect();
    if path.file_name().is_none() {
      // `.`, `..` and `/` have no name to remove; use the real one.
      match fs::canonicalize(&path) {
        Ok(real) => path = real,
        Err(err) => return self.report.fail(&path, err),
      }
    }
    let meta = match fs::symlink_metadata(&path) {
      Ok(meta) => meta,
      Err(err) => return self.report.fail(&path, err),
    };

    if meta.is_dir() {
      match self.refusal(&path) {
        Some(reason) => self.report.fail(&path, reason),
        None => self.add_tree(&path, true),
      }
    } else if meta.file_type().is_block_device() || is_device_link(&path, &meta) {
      if self.is_new(&fs::canonicalize(&path).unwrap_or_else(|_| path.clone())) {
        self.targets.devices.push(path);
      }
    } else {
      self.add_entry(path, &meta);
    }
  }

  fn refusal(&self, path: &Path) -> Option<&'static str> {
    let real = match fs::canonicalize(path) {
      Ok(real) => real,
      Err(_) => return Some("cannot resolve the real path"),
    };
    if real == Path::new("/") {
      return Some("refusing to process '/'");
    }
    self
      .homes
      .iter()
      .any(|home| home.starts_with(&real))
      .then_some("refusing to process the home directory or a directory that contains it")
  }

  /// Adds everything below `root`, and the directory itself when `include_root` is set.
  pub fn add_tree(&mut self, root: &Path, include_root: bool) {
    let first = self.targets.directories.len();
    let mut walker = WalkDir::new(root)
      .follow_links(false)
      .follow_root_links(false)
      .into_iter();

    while let Some(entry) = walker.next() {
      let entry = match entry {
        Ok(entry) => entry,
        Err(err) => {
          let path = err.path().unwrap_or(root).to_path_buf();
          match err.io_error() {
            Some(io) => self.report.fail(&path, format!("cannot read: {io}")),
            None => self.report.fail(&path, err),
          }
          continue;
        }
      };
      let path = entry.path();
      let is_root = entry.depth() == 0;

      if entry.file_type().is_dir() {
        if !is_root && self.is_mount_point(path) {
          walker.skip_current_dir();
          self.report.skip(path, "another filesystem is mounted here");
        } else if (!is_root || include_root) && self.is_new(path) {
          self.targets.directories.push(entry.into_path());
        }
        continue;
      }
      if is_root {
        continue;
      }
      match entry.metadata() {
        Ok(meta) => self.add_entry(entry.into_path(), &meta),
        Err(err) => self.report.fail(path, format!("cannot inspect: {err}")),
      }
    }
    // The walk yields parents first; removal needs the opposite.
    self.targets.directories[first..].reverse();
  }

  fn is_mount_point(&self, path: &Path) -> bool {
    fs::canonicalize(path).is_ok_and(|real| self.mount_points.contains(&real))
  }

  fn add_entry(&mut self, path: PathBuf, meta: &Metadata) {
    let kind = meta.file_type();
    if kind.is_file() {
      if self.is_new(&path) {
        self.targets.files.push(FileTarget::new(path, meta));
      }
    } else if kind.is_symlink() || kind.is_fifo() || kind.is_socket() {
      if self.is_new(&path) {
        self.targets.links.push(path);
      }
    } else {
      self.report.skip(&path, "device nodes are not processed");
    }
  }

  /// Records an entry by its real parent and name, so the last component is not followed.
  fn is_new(&mut self, path: &Path) -> bool {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
      return self.seen.insert(path.to_path_buf());
    };
    let parent = if parent.as_os_str().is_empty() {
      Path::new(".")
    } else {
      parent
    };
    if !self.parents.contains_key(parent) {
      let real = fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
      self.parents.insert(parent.to_path_buf(), real);
    }
    self.seen.insert(self.parents[parent].join(name))
  }
}

/// Links in /dev (`/dev/disk/by-id`, `/dev/mapper`) are names of a device.
fn is_device_link(path: &Path, meta: &Metadata) -> bool {
  meta.is_symlink()
    && path.starts_with("/dev")
    && fs::metadata(path).is_ok_and(|target| target.file_type().is_block_device())
}

fn is_glob_pattern(value: &OsStr) -> bool {
  value
    .as_encoded_bytes()
    .iter()
    .any(|byte| b"*?[".contains(byte))
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::symlink;
  use tempfile::tempdir;

  fn collect(inputs: &[&Path], mounts: &[Mount], homes: Vec<PathBuf>) -> (Targets, Report) {
    let mut report = Report::default();
    let mut collector = Collector::new(mounts, homes, &mut report);
    for input in inputs {
      collector.add_input(input.as_os_str());
    }
    (collector.finish(), report)
  }

  #[test]
  fn links_are_never_followed() {
    let dir = tempdir().unwrap();
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("precious"), "x").unwrap();
    let link = dir.path().join("link");
    symlink(&outside, &link).unwrap();

    for input in [link.clone(), PathBuf::from(format!("{}/", link.display()))] {
      let (targets, report) = collect(&[&input], &[], Vec::new());
      assert!(targets.files.is_empty() && targets.directories.is_empty());
      assert_eq!(targets.links, std::slice::from_ref(&link));
      assert!(report.success());
    }
  }

  #[test]
  fn repeated_entries_are_collected_once_with_children_first() {
    let dir = tempdir().unwrap();
    let tree = dir.path().join("tree");
    let sub = tree.join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::write(sub.join("file"), "x").unwrap();
    let detour = tree.join("sub/../sub/file");

    let (targets, _) = collect(&[&tree, &sub, &detour], &[], Vec::new());
    assert_eq!(targets.files.len(), 1);
    assert_eq!(targets.directories, [sub, tree]);
  }

  #[test]
  fn home_and_its_ancestors_are_refused() {
    let dir = tempdir().unwrap();
    let home = dir.path().join("home/user");
    fs::create_dir_all(home.join("docs")).unwrap();

    for refused in [home.clone(), dir.path().join("home"), home.join("docs/..")] {
      let (targets, report) = collect(&[&refused], &[], vec![home.clone()]);
      assert!(targets.is_empty(), "{refused:?}");
      assert_eq!(report.failed.len(), 1);
    }
    let (targets, _) = collect(&[&home.join("docs")], &[], vec![home.clone()]);
    assert_eq!(targets.directories.len(), 1);
    let (targets, _) = collect(&[Path::new("/home/..")], &[], Vec::new());
    assert!(targets.is_empty());
  }

  #[test]
  fn nested_mount_is_skipped() {
    let dir = tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap().join("tree");
    fs::create_dir_all(root.join("mnt")).unwrap();
    fs::write(root.join("mnt/precious"), "x").unwrap();
    fs::write(root.join("file"), "x").unwrap();
    let mount = Mount {
      device: "8:1".into(),
      mount_point: root.join("mnt"),
      fs_type: "ext4".into(),
      source: "/dev/sda1".into(),
    };

    let (targets, report) = collect(&[&root], &[mount], Vec::new());
    assert_eq!(targets.files.len(), 1);
    assert_eq!(report.skipped.len(), 1);
  }

  #[test]
  fn glob_does_not_match_hidden_files() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join(".hidden"), "x").unwrap();
    fs::write(dir.path().join("shown"), "x").unwrap();
    let (targets, _) = collect(&[&dir.path().join("*")], &[], Vec::new());
    assert_eq!(targets.files.len(), 1);
    assert!(targets.files[0].path.ends_with("shown"));
  }
}
