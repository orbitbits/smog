//! Discovery of trash directories (FreeDesktop.org trash specification).

use std::collections::BTreeSet;
use std::fs::{self, Metadata};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::mounts::Mount;

/// Parts of a trash directory that hold data or its traces: `info` stores the original path and
/// deletion date of each file, `expunged` what a file manager could not delete yet.
pub const TRASH_PARTS: [&str; 3] = ["files", "info", "expunged"];

/// Per-directory size cache, which contains names of deleted directories.
pub const SIZE_CACHE: &str = "directorysizes";

const STICKY_BIT: u32 = 0o1000;

/// Trash directories of the user: the one in HOME and one per mounted volume.
pub fn trash_dirs(
  home: Option<&Path>,
  data_home: Option<&Path>,
  mounts: &[Mount],
  uid: u32,
) -> Vec<PathBuf> {
  let home_trash = home.map(|home| home.join(".local/share/Trash"));
  let data_trash = data_home
    .filter(|dir| dir.is_absolute())
    .map(|dir| dir.join("Trash"));
  let volumes = mounts
    .iter()
    .filter(|mount| mount.fs_type != "autofs")
    .flat_map(|mount| volume_trash_dirs(&mount.mount_point, uid));

  let found: BTreeSet<PathBuf> = home_trash
    .into_iter()
    .chain(data_trash)
    .filter(|dir| dir.is_dir())
    .chain(volumes)
    .filter_map(|dir| fs::canonicalize(dir).ok())
    .collect();
  found.into_iter().collect()
}

/// `$top/.Trash/$uid` and `$top/.Trash-$uid`. Both live where other users may write, so they
/// must be real directories owned by the user, and the shared parent must be sticky.
fn volume_trash_dirs(top: &Path, uid: u32) -> Vec<PathBuf> {
  let real_dir =
    |path: &Path| -> Option<Metadata> { fs::symlink_metadata(path).ok().filter(Metadata::is_dir) };
  let owned = |path: &PathBuf| real_dir(path).is_some_and(|meta| meta.uid() == uid);

  let shared = top.join(".Trash");
  let shared_is_safe =
    real_dir(&shared).is_some_and(|meta| meta.permissions().mode() & STICKY_BIT != 0);

  let mut dirs = Vec::new();
  if shared_is_safe {
    dirs.push(shared.join(uid.to_string()));
  }
  dirs.push(top.join(format!(".Trash-{uid}")));
  dirs.retain(owned);
  dirs
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::symlink;
  use tempfile::tempdir;

  #[test]
  fn home_trash_is_listed_once() {
    let home = tempdir().unwrap();
    let data = home.path().join(".local/share");
    fs::create_dir_all(data.join("Trash")).unwrap();
    assert_eq!(trash_dirs(Some(home.path()), Some(&data), &[], 1).len(), 1);
  }

  #[test]
  fn volume_trash_requires_owner_sticky_bit_and_real_directory() {
    let uid = nix::unistd::getuid().as_raw();
    let top = tempdir().unwrap();
    let own = top.path().join(format!(".Trash-{uid}"));
    let shared = top.path().join(".Trash");
    fs::create_dir_all(shared.join(uid.to_string())).unwrap();
    fs::create_dir(&own).unwrap();

    assert_eq!(
      volume_trash_dirs(top.path(), uid),
      std::slice::from_ref(&own)
    );
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o1777)).unwrap();
    assert_eq!(volume_trash_dirs(top.path(), uid).len(), 2);
    assert!(volume_trash_dirs(top.path(), uid + 1).is_empty());

    fs::remove_dir(&own).unwrap();
    symlink(&shared, &own).unwrap();
    assert_eq!(volume_trash_dirs(top.path(), uid).len(), 1);
  }
}
