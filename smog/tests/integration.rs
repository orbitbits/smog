use std::fs;
use std::process::Command;

use tempfile::tempdir;

#[test]
#[ignore = "requires GUI (zenity)"]
fn test_smog_with_zenity_env() {
  if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
    return;
  }

  let dir = tempdir().unwrap();
  let file_path = dir.path().join("test_file_env.txt");
  fs::write(&file_path, "env test").unwrap();

  let exe = env!("CARGO_BIN_EXE_smog");

  let status = Command::new(exe)
    .arg(file_path.to_str().unwrap())
    .env("SMOG_USE_ZENITY", "1")
    .status()
    .expect("Failed to execute smog with zenity env");

  assert!(status.success());
  assert!(!file_path.exists());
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
