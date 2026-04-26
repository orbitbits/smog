mod clean;
mod config;
mod disk;
mod file_utils;
mod icons;
mod macros;
mod output;
pub mod shred; // New modularized shred subsystem
mod sys_checks;
mod trash_utils;

use crate::clean::{clean_paths, clean_trash};
use crate::config::{APP_NAME, SPACE, credits_string};
use crate::disk::WipeMode;
use crate::output::println_safe;
use crate::sys_checks::{ignore_superuser, verify_dependencies, verify_os};
use clap::{ArgAction, Parser, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliDiskMode {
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

#[derive(Parser)]
#[command(
  name = config::APP_NAME,
  version = config::APP_VERSION,
  author = config::APP_AUTHOR,
  about = config::APP_DESCRIPTION,
  after_help = "\
EXAMPLES:
    smog --trash              Empty the trash without confirmation
    smog --trash --confirm    Empty the trash with confirmation prompt
    smog file.txt             Remove file.txt without confirmation
    smog my_folder --confirm  Remove folder with confirmation prompt
    smog '*.txt'              Remove all .txt files in the current directory
    smog 'my/folder/*.txt'    Remove all .txt files from my/folder
    smog /dev/sdX             Securely wipe a block device (root only)
    smog /dev/sdX --mode discard

ENVIRONMENT VARIABLES:
    SMOG_USE_ZENITY=1         Always use Zenity dialogs for confirmation and progress (GUI mode)
    SMOG_USE_PROGRESSBAR=1    Force one indicatif progress bar for the total number of files
\nNote: These variables are optional and can be set for a better user experience."
)]
struct Cli {
  #[arg(help = "file/folder path or glob pattern(s) to remove securely", num_args = 1..)]
  targets: Vec<String>,

  #[arg(long = "trash", action = ArgAction::SetTrue, help = "empty the trash securely")]
  trash: bool,

  #[arg(long = "confirm", action = ArgAction::SetTrue, help = "ask for confirmation before removing")]
  confirm: bool,

  #[arg(
    short = 'n',
    long = "iterations",
    help = "number of overwrite iterations (default: 3 for files, 1 for block devices)"
  )]
  iterations: Option<String>,

  #[arg(
    long = "mode",
    value_enum,
    help = "block device wipe mode: overwrite or discard (default: auto)"
  )]
  mode: Option<CliDiskMode>,

  #[arg(short = 'k', long = "kill", action = ArgAction::SetTrue, help = "safely remove and close the terminal (terminal only)")]
  kill: bool,

  #[arg(short = 'c', long = "credits", action = ArgAction::SetTrue, help = "show credits")]
  credits: bool,
}

fn main() {
  verify_os(&format!(
    "{} is only compatible with \"posix\" systems.",
    APP_NAME
  ));

  if std::env::var("SMOG_USE_ZENITY")
    .ok()
    .is_some_and(|value| value == "1")
  {
    verify_dependencies("The following dependencies are missing: ", &["zenity"]);
  }

  let cli = Cli::parse();

  if cli.credits {
    println_safe!("{}", &credits_string());
    return;
  }

  println_safe!("{SPACE}{} — {}", APP_NAME, "Secure Data Erasure");
  if cli.trash {
    ignore_superuser(&format!(
      "{} cannot empty trash as superuser (root). Aborted!",
      APP_NAME
    ));
    clean_trash(
      cli.iterations.as_deref().unwrap_or("3"),
      cli.kill,
      cli.confirm,
    );
  } else if !cli.targets.is_empty() {
    clean_paths(
      &cli.targets,
      cli.iterations.as_deref(),
      cli.mode.map(Into::into),
      cli.kill,
      cli.confirm,
    );
  } else {
    eprintln_safe!("Error: Provide at least one file/folder path (or glob) or use --trash");
    std::process::exit(1);
  }
}
