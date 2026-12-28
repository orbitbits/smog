//! Helpers to run the real binary against temporary directories.
//!
//! Rules for tests that run the binary, because it destroys data:
//! - only relative targets inside the temporary directory; refusals of `/` and HOME are covered by
//!   unit tests that collect targets without destroying them;
//! - never `--trash`, which reaches the trash of every volume mounted on the machine.
// `allow-unwrap-in-tests` only covers functions marked with `#[test]`.
#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::{Command, Output, Stdio};

pub fn smog(dir: &Path) -> Command {
  let mut command = Command::new(env!("CARGO_BIN_EXE_smog"));
  command
    .current_dir(dir)
    .env("HOME", "/nonexistent")
    .env_remove("SMOG_USE_GUI")
    .env_remove("SMOG_USE_PROGRESSBAR")
    .stdin(Stdio::null());
  command
}

pub fn run(dir: &Path, args: &[&str]) -> Output {
  smog(dir).args(args).output().unwrap()
}

pub fn code(dir: &Path, args: &[&str]) -> Option<i32> {
  run(dir, args).status.code()
}
