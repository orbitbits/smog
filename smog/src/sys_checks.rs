use std::env;
use std::path::{Path, PathBuf};

pub fn verify_os(message: &str) {
  if !cfg!(unix) {
    eprintln!("{message}");
    std::process::exit(1);
  }
}

pub fn is_superuser() -> bool {
  let euid = unsafe { libc::geteuid() };
  euid == 0
}

pub fn ignore_superuser(message: &str) {
  if is_superuser() {
    eprintln!("{message}");
    std::process::exit(1);
  }
}

pub fn verify_dependencies(message: &str, dependencies: &[&str]) {
  for dep in dependencies {
    if !binary_in_path(dep) {
      eprintln!("{}{}", message, dep);
      std::process::exit(1);
    }
  }
}

fn binary_in_path(binary: &str) -> bool {
  if binary.contains(std::path::MAIN_SEPARATOR) {
    return Path::new(binary).is_file();
  }

  let Some(paths) = env::var_os("PATH") else {
    return false;
  };

  env::split_paths(&paths).any(|dir| is_executable_file(dir.join(binary)))
}

fn is_executable_file(path: PathBuf) -> bool {
  path.is_file()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_binary_in_path_for_missing_binary() {
    assert!(!binary_in_path("smog-binary-that-should-not-exist"));
  }
}
