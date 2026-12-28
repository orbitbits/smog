use std::{path::Path, process::Command};

fn git(args: &[&str]) -> Option<String> {
  let output = Command::new("git").args(args).output().ok()?;
  output
    .status
    .success()
    .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Reads a key of `[package.metadata]`, which Cargo does not expose to the build script.
fn extract_value(content: &str, key: &str) -> Option<String> {
  content
    .lines()
    .find(|line| line.trim_start().starts_with(key))
    .and_then(|line| line.split('=').nth(1))
    .map(|v| v.trim().trim_matches('"').to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  println!("cargo:rerun-if-changed=build.rs");
  println!("cargo:rerun-if-changed=Cargo.toml");

  // HEAD changes on a branch switch and its reflog on every commit; without both
  // the embedded commit goes stale.
  for name in ["HEAD", "logs/HEAD"] {
    if let Some(path) = git(&["rev-parse", "--git-path", name])
      && Path::new(&path).exists()
    {
      println!("cargo:rerun-if-changed={path}");
    }
  }

  let cargo_toml = std::fs::read_to_string("Cargo.toml")?;
  let metadata = |key: &str, default: &str| {
    extract_value(&cargo_toml, key).unwrap_or_else(|| default.to_string())
  };
  let unknown = || "unknown".to_string();

  println!(
    "cargo:rustc-env=COPYRIGHT_YEAR={}",
    metadata("copyright_year", "2026")
  );
  println!(
    "cargo:rustc-env=PROJECT_MAINTAINER={}",
    metadata("maintainer", "Unknown")
  );
  println!(
    "cargo:rustc-env=GIT_COMMIT={}",
    git(&["rev-parse", "HEAD"]).unwrap_or_else(unknown)
  );
  println!(
    "cargo:rustc-env=GIT_DATE={}",
    git(&["show", "-s", "--format=%cs", "HEAD"]).unwrap_or_else(unknown)
  );
  Ok(())
}
