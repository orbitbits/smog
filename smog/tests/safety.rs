//! Regression tests: only the requested data is destroyed, and the result is reported truthfully.

mod common;

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};

use common::{code, run, smog};
use tempfile::tempdir;

#[test]
fn neighbors_with_short_names_survive() {
  let dir = tempdir().unwrap();
  let neighbors: Vec<String> = ('a'..='z').chain('0'..='9').map(String::from).collect();
  for name in &neighbors {
    fs::write(dir.path().join(name), name).unwrap();
  }
  for name in ["Z", "zz", "zzz"] {
    fs::write(dir.path().join(name), "secret").unwrap();
  }

  assert_eq!(code(dir.path(), &["Z", "zz", "zzz"]), Some(0));
  for name in &neighbors {
    assert_eq!(&fs::read_to_string(dir.path().join(name)).unwrap(), name);
  }
  assert_eq!(fs::read_dir(dir.path()).unwrap().count(), neighbors.len());
}

#[test]
fn symlink_destinations_survive() {
  let dir = tempdir().unwrap();
  let path = dir.path();
  fs::create_dir_all(path.join("outside/empty")).unwrap();
  fs::write(path.join("outside/precious"), "precious").unwrap();
  fs::create_dir(path.join("tree")).unwrap();
  symlink("../outside", path.join("tree/link")).unwrap();
  symlink("outside/precious", path.join("file_link")).unwrap();
  symlink("outside", path.join("dir_link")).unwrap();

  assert_eq!(code(path, &["tree", "file_link", "dir_link/"]), Some(0));
  for removed in ["tree", "file_link", "dir_link"] {
    assert!(
      fs::symlink_metadata(path.join(removed)).is_err(),
      "{removed}"
    );
  }
  assert_eq!(
    fs::read_to_string(path.join("outside/precious")).unwrap(),
    "precious"
  );
  assert!(path.join("outside/empty").exists());
}

#[test]
fn failures_change_the_exit_status() {
  let dir = tempdir().unwrap();
  let path = dir.path();
  fs::write(path.join("read_only"), "x").unwrap();
  fs::set_permissions(path.join("read_only"), fs::Permissions::from_mode(0o400)).unwrap();
  fs::write(path.join("file"), "x").unwrap();

  assert_eq!(code(path, &["missing"]), Some(1));
  assert_eq!(code(path, &["*.none"]), Some(1));
  assert_eq!(code(path, &["read_only"]), Some(1));
  assert_eq!(
    code(path, &["file", "--confirm"]),
    Some(1),
    "no terminal to confirm"
  );
  assert_eq!(code(path, &["file", "-n", "abc"]), Some(2));
  assert_eq!(code(path, &["file", "--mode", "overwrite"]), Some(2));
  assert_eq!(fs::read_to_string(path.join("file")).unwrap(), "x");
  assert_eq!(fs::read_to_string(path.join("read_only")).unwrap(), "x");
}

#[test]
fn names_that_are_not_utf8_are_destroyed() {
  let dir = tempdir().unwrap();
  let name = OsStr::from_bytes(b"caf\xe9");
  fs::write(dir.path().join(name), "x").unwrap();
  assert!(smog(dir.path()).arg(name).status().unwrap().success());
  assert!(!dir.path().join(name).exists());
}

#[test]
fn closed_output_does_not_stop_the_operation() {
  let dir = tempdir().unwrap();
  let folder = dir.path().join("folder");
  fs::create_dir(&folder).unwrap();
  for index in 0..20 {
    fs::write(folder.join(index.to_string()), "x").unwrap();
  }
  let full = fs::OpenOptions::new()
    .write(true)
    .open("/dev/full")
    .unwrap();
  let output = smog(dir.path())
    .arg("folder")
    .stdout(full)
    .output()
    .unwrap();
  assert!(
    output.status.success(),
    "{}",
    String::from_utf8_lossy(&output.stderr)
  );
  assert!(!folder.exists());
}

#[test]
fn dry_run_changes_nothing() {
  let dir = tempdir().unwrap();
  let path = dir.path();
  fs::create_dir(path.join("folder")).unwrap();
  fs::write(path.join("folder/file"), "content").unwrap();
  assert_eq!(code(path, &["folder", "--dry-run"]), Some(0));
  assert_eq!(code(path, &["--free-space", ".", "--dry-run"]), Some(0));
  assert_eq!(
    fs::read_to_string(path.join("folder/file")).unwrap(),
    "content"
  );
}

#[test]
fn json_report_is_the_only_stdout_content() {
  let dir = tempdir().unwrap();
  fs::write(dir.path().join("file"), "12345").unwrap();
  let output = run(dir.path(), &["file", "missing", "--json"]);
  assert_eq!(output.status.code(), Some(1));
  let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
  assert_eq!(report["processed"][0]["bytes"], 5);
  assert_eq!(report["failed"][0]["path"], "missing");
  assert_eq!(report["canceled"], false);
}
