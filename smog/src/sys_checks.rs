use std::env;
use std::path::PathBuf;

use nix::unistd::{User, geteuid, getuid};

pub fn is_superuser() -> bool {
  geteuid().is_root()
}

pub fn binary_in_path(binary: &str) -> bool {
  env::var_os("PATH")
    .is_some_and(|paths| env::split_paths(&paths).any(|dir| dir.join(binary).is_file()))
}

/// Home directories to protect: the one in the environment and the one of the account.
pub fn home_dirs() -> Vec<PathBuf> {
  let account = User::from_uid(getuid()).ok().flatten().map(|user| user.dir);
  env::var_os("HOME")
    .map(PathBuf::from)
    .into_iter()
    .chain(account)
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn missing_binary_is_not_found() {
    assert!(!binary_in_path("smog-binary-that-should-not-exist"));
  }
}
