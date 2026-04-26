//! Application configuration and build-time constants
//! These values are populated by build.rs

/// Application name
pub const APP_NAME: &str = "smog";

/// Space between texts
pub const SPACE: &str = "  ";

/// Application version
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Application description
pub const APP_DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

/// Project author
pub const APP_AUTHOR: &str = env!("CARGO_PKG_AUTHORS");

/// Project repository
pub const APP_REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// Copyright year
pub const COPYRIGHT_YEAR: &str = env!("COPYRIGHT_YEAR");

/// Project maintainer
pub const PROJECT_MAINTAINER: &str = env!("PROJECT_MAINTAINER");

/// Git commit hash
pub const GIT_COMMIT: &str = env!("GIT_COMMIT");

/// Git commit date
pub const GIT_DATE: &str = env!("GIT_DATE");

/// Build profile (debug/release)
pub const BUILD_PROFILE: &str = env!("BUILD_PROFILE");

/// Get full credits string
pub fn credits_string() -> String {
  let sep: String = "-".repeat(50);
  let space: String = " ".repeat(16);
  format!(
    "\n{} - Version {}\n
    {space}Credits:\n\
    {sep}\n\
     Authors:\n    {}\n\
     Maintainer: {}\n\
     Repository: {}\n\n\
     Git Information:\n\
     Commit: {}\n\
     Date: {}\n\n\
     UI dependencies:\n\
     > zenity (optional)\n\n\
    {sep}\n\
     Copyright © {} {}\n\
     Project page: {}\n\
    {sep}",
    APP_NAME,
    APP_VERSION,
    APP_AUTHOR,
    PROJECT_MAINTAINER,
    APP_REPOSITORY,
    GIT_COMMIT,
    GIT_DATE,
    COPYRIGHT_YEAR,
    PROJECT_MAINTAINER,
    APP_REPOSITORY
  )
}

/// Get version string (for potential future use)
#[allow(dead_code)]
pub fn version_string() -> String {
  format!("{} v{} (build: {})", APP_NAME, APP_VERSION, BUILD_PROFILE)
}
