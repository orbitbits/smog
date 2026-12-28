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

/// Product page
pub const APP_PAGE: &str = env!("CARGO_PKG_HOMEPAGE");

/// SPDX identifier of the license
pub const APP_LICENSE: &str = env!("CARGO_PKG_LICENSE");

/// Copyright year
pub const COPYRIGHT_YEAR: &str = env!("COPYRIGHT_YEAR");

/// Project maintainer
pub const PROJECT_MAINTAINER: &str = env!("PROJECT_MAINTAINER");

/// Git commit hash
pub const GIT_COMMIT: &str = env!("GIT_COMMIT");

/// Git commit date
pub const GIT_DATE: &str = env!("GIT_DATE");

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
    {sep}\n\
     Copyright © {} {}\n\
     License: {}\n\
     Page: {}\n\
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
    APP_LICENSE,
    APP_PAGE
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn credits_show_the_license_and_the_current_pages() {
    let credits = credits_string();
    assert!(credits.contains("\nLicense: GPL-3.0-only\n"));
    assert!(credits.contains("\nPage: https://orbitbits.com/smog\n"));
    assert!(credits.contains("<https://williamcanin.orbitbits.com>"));
  }
}
