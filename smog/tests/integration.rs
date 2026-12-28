mod common;

use std::fs;
use std::process::Command;

use tempfile::tempdir;

#[test]
fn window_without_a_display_touches_nothing() {
  let dir = tempdir().unwrap();
  let file = dir.path().join("file");
  fs::write(&file, "content").unwrap();
  // No variable at all, and a display that does not exist.
  for display in [None, Some(":54321")] {
    let mut command = common::smog(dir.path());
    command
      .arg("file")
      .env("SMOG_USE_GUI", "1")
      .env_remove("WAYLAND_DISPLAY")
      .env_remove("WAYLAND_SOCKET")
      .env_remove("DISPLAY");
    if let Some(display) = display {
      command.env("DISPLAY", display);
    }
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{display:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("cannot open a window"), "{message}");
    assert!(!message.contains("panicked"), "{message}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "content");
  }
}

#[test]
fn test_smog_file() {
  let dir = tempdir().unwrap();
  let file_path = dir.path().join("test_file.txt");
  fs::write(&file_path, "secret content").unwrap();

  let exe = env!("CARGO_BIN_EXE_smog");

  let status = Command::new(exe)
    .arg(file_path.to_str().unwrap())
    .status()
    .expect("Failed to execute smog");

  assert!(status.success());
  assert!(!file_path.exists());
}

#[test]
fn test_smog_folder() {
  let dir = tempdir().unwrap();
  let folder_path = dir.path().join("test_folder");
  fs::create_dir(&folder_path).unwrap();

  let subfile = folder_path.join("subfile.txt");
  fs::write(&subfile, "secret folder content").unwrap();

  let exe = env!("CARGO_BIN_EXE_smog");

  let status = Command::new(exe)
    .arg(folder_path.to_str().unwrap())
    .status()
    .expect("Failed to execute smog");

  assert!(status.success());
  assert!(!folder_path.exists());
}

#[test]
fn test_smog_glob_pattern_for_txt_files() {
  let dir = tempdir().unwrap();
  let txt_file_1 = dir.path().join("a.txt");
  let txt_file_2 = dir.path().join("b.txt");
  let keep_file = dir.path().join("keep.log");
  fs::write(&txt_file_1, "secret content 1").unwrap();
  fs::write(&txt_file_2, "secret content 2").unwrap();
  fs::write(&keep_file, "keep me").unwrap();

  let exe = env!("CARGO_BIN_EXE_smog");
  let pattern = format!("{}/*.txt", dir.path().display());
  let status = Command::new(exe)
    .arg(&pattern)
    .status()
    .expect("Failed to execute smog with glob pattern");

  assert!(status.success());
  assert!(!txt_file_1.exists());
  assert!(!txt_file_2.exists());
  assert!(keep_file.exists());
}

#[test]
fn test_smog_multiple_targets() {
  let dir = tempdir().unwrap();
  let file_a = dir.path().join("alpha.txt");
  let file_b = dir.path().join("beta.txt");
  fs::write(&file_a, "alpha").unwrap();
  fs::write(&file_b, "beta").unwrap();

  let exe = env!("CARGO_BIN_EXE_smog");
  let status = Command::new(exe)
    .arg(file_a.to_str().unwrap())
    .arg(file_b.to_str().unwrap())
    .status()
    .expect("Failed to execute smog with multiple targets");

  assert!(status.success());
  assert!(!file_a.exists());
  assert!(!file_b.exists());
}

#[test]
fn test_default_progressbar_output() {
  let dir = tempdir().unwrap();
  let file_path = dir.path().join("test_file_default_progress.txt");
  fs::write(&file_path, "secret content").unwrap();

  let exe = env!("CARGO_BIN_EXE_smog");
  let output = Command::new(exe)
    .arg(file_path.to_str().unwrap())
    .output()
    .expect("Failed to execute smog");

  assert!(output.status.success());
  assert!(!file_path.exists());

  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("smog:"));
  assert!(stdout.contains("100%"));
  assert!(stdout.contains("▓"));
}

#[test]
fn keep_overwrites_and_verifies_without_removing() {
  let dir = tempdir().unwrap();
  let file = dir.path().join("file");
  let content = vec![b'x'; 10_000];
  fs::write(&file, &content).unwrap();
  assert_eq!(
    common::code(dir.path(), &["file", "--keep", "--verify"]),
    Some(0)
  );
  let after = fs::read(&file).unwrap();
  assert_eq!(after.len(), content.len());
  assert_ne!(after, content);
}

#[test]
fn generates_completions() {
  let dir = tempdir().unwrap();
  for shell in ["bash", "zsh", "fish"] {
    let script = common::run(dir.path(), &["--completions", shell]);
    assert!(script.status.success());
    assert!(String::from_utf8_lossy(&script.stdout).contains("free-space"));
  }
}
