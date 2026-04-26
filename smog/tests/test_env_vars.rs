use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_progressbar_env_var() {
  let dir = tempdir().unwrap();
  let file_path = dir.path().join("test_file_progress.txt");
  fs::write(&file_path, "progress test").unwrap();
  let exe = env!("CARGO_BIN_EXE_smog");
  let status = Command::new(exe)
    .arg(file_path.to_str().unwrap())
    .env("SMOG_USE_PROGRESSBAR", "1")
    .env_remove("SMOG_USE_ZENITY")
    .status()
    .expect("Failed to execute smog with progressbar env");
  assert!(status.success());
  assert!(!file_path.exists());
}
