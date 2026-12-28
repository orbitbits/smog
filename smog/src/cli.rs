//! Command line definition.

use clap::{ArgGroup, Parser, ValueEnum, ValueHint};
use clap_complete::Shell;
use std::path::PathBuf;

use crate::config;
use crate::disk::WipeMode;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliDiskMode {
  Overwrite,
  Discard,
}

impl From<CliDiskMode> for WipeMode {
  fn from(value: CliDiskMode) -> Self {
    match value {
      CliDiskMode::Overwrite => Self::Overwrite,
      CliDiskMode::Discard => Self::Discard,
    }
  }
}

#[derive(Debug, Parser)]
#[command(
  name = config::APP_NAME,
  version = config::APP_VERSION,
  author = config::APP_AUTHOR,
  about = config::APP_DESCRIPTION,
  group = ArgGroup::new("operation").required(true),
  after_help = "\
EXAMPLES:
    $ smog file.txt             Destroy file.txt without confirmation
    $ smog my_folder --confirm  Destroy a folder after a confirmation prompt
    $ smog 'my/folder/*.txt'    Destroy all .txt files from my/folder
    $ smog my_folder --dry-run  Show what would be destroyed
    $ smog --trash              Empty the trash
    $ smog --free-space ~       Overwrite the free space of the filesystem of ~
    # smog /dev/sdX             Wipe a block device (root only) [EXPERIMENTAL]
    # smog /dev/sdX --mode discard

EXIT STATUS:
    0  Everything was done
    1  Something failed, was skipped or was canceled
    2  Invalid usage

ENVIRONMENT VARIABLES:
    SMOG_USE_ZENITY=1         Use Zenity dialogs for confirmation and progress (GUI mode)
    SMOG_USE_PROGRESSBAR=1    Use one progress bar for the total number of files
    SMOG_THREADS=N            Number of files processed at the same time
    NO_COLOR=1                Disable colors"
)]
pub struct Cli {
  /// File, folder, glob pattern or block device to destroy
  #[arg(group = "operation", value_hint = ValueHint::AnyPath)]
  pub targets: Vec<std::ffi::OsString>,

  /// Empty the trash of the user, including the one of each mounted volume
  #[arg(long, group = "operation")]
  pub trash: bool,

  /// Overwrite the free space of the filesystem that contains DIR
  #[arg(long, value_name = "DIR", group = "operation", value_hint = ValueHint::DirPath)]
  pub free_space: Option<PathBuf>,

  /// Ask for confirmation before starting
  #[arg(long)]
  pub confirm: bool,

  /// Show what would be done without changing anything
  #[arg(long)]
  pub dry_run: bool,

  /// Exact number of overwrite passes [default: 3 for files, 1 for devices and free space]
  #[arg(short = 'n', long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..=100))]
  pub iterations: Option<u32>,

  /// Read the last pass back and compare it before removing the file
  #[arg(long, conflicts_with = "free_space")]
  pub verify: bool,

  /// Also destroy your read-only files, changing their permissions
  #[arg(long, conflicts_with = "free_space")]
  pub force: bool,

  /// Overwrite the content but keep the files
  #[arg(long, conflicts_with_all = ["trash", "free_space"])]
  pub keep: bool,

  /// Block device wipe mode [default: discard on SSD, overwrite otherwise]
  #[arg(long, value_enum, conflicts_with_all = ["trash", "free_space"])]
  pub mode: Option<CliDiskMode>,

  /// Write a JSON report to stdout and messages to stderr
  #[arg(long)]
  pub json: bool,

  /// Close the terminal when everything succeeds
  #[arg(short, long, conflicts_with = "dry_run")]
  pub kill: bool,

  /// Print a shell completion script
  #[arg(long, value_name = "SHELL", group = "operation", exclusive = true)]
  pub completions: Option<Shell>,

  /// Print the man page
  #[arg(long, group = "operation", exclusive = true)]
  pub man: bool,

  /// Show credits
  #[arg(short, long, group = "operation", exclusive = true)]
  pub credits: bool,
}

#[cfg(test)]
mod tests {
  use super::*;
  use clap::CommandFactory;

  #[test]
  fn definition_is_valid() {
    Cli::command().debug_assert();
  }

  #[test]
  fn invalid_combinations_are_rejected() {
    let accepts = |args: &str| Cli::try_parse_from(args.split(' ')).is_ok();
    for args in [
      "smog a b -n 1",
      "smog --trash --force",
      "smog --free-space / -n 2",
      "smog --man",
    ] {
      assert!(accepts(args), "{args}");
    }
    for args in [
      "smog",
      "smog a -n abc",
      "smog a -n 0",
      "smog a -n 101",
      "smog --trash a",
      "smog --trash --mode discard",
      "smog --free-space / a",
      "smog --free-space / --verify",
      "smog --man a",
      "smog a --kill --dry-run",
    ] {
      assert!(!accepts(args), "{args}");
    }
  }
}
