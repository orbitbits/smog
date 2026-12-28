mod clean;
mod cli;
mod config;
mod disk;
mod file_utils;
mod free_space;
mod gui;
mod icons;
mod macros;
mod mounts;
mod output;
mod report;
mod shred;
mod sys_checks;
mod sysfs;
mod targets;
mod trash_utils;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};
use clap_complete::Shell;
use nix::sys::signal::{Signal, kill};
use nix::unistd::{getppid, getuid};

use crate::clean::{
  DEFAULT_FILE_PASSES, RunOptions, UiMode, confirmed, destroy, empty_trash, wipe_devices,
};
use crate::cli::Cli;
use crate::config::{APP_NAME, SPACE, credits_string};
use crate::disk::WipeOptions;
use crate::gui::Outcome;
use crate::mounts::read_mounts;
use crate::output::printable;
use crate::report::Report;
use crate::shred::ShredOptions;
use crate::targets::Collector;

const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
  let cli = Cli::parse();

  if cli.credits {
    println_safe!("{}", credits_string());
    return ExitCode::SUCCESS;
  }
  if let Some(shell) = cli.completions {
    return print_completions(shell);
  }
  if cli.json {
    output::send_messages_to_stderr();
  }

  println_safe!("{SPACE}{APP_NAME} — Secure Data Erasure");
  let result = match UiMode::from_env() {
    Some(ui) => run(&cli, ui),
    None => {
      let cli = cli.clone();
      let work = move |window| run(&cli, UiMode::Gui(window));
      gui::run(work, describe).unwrap_or_else(|message| Err(Failure::Operation(message)))
    }
  };
  let report = match result {
    Ok(report) => report,
    Err(Failure::Usage(message)) => return usage_error(&message),
    Err(Failure::Operation(message)) => {
      eprintln_safe!("Error: {message}");
      return ExitCode::FAILURE;
    }
  };

  if cli.json {
    let written = serde_json::to_writer_pretty(io::stdout().lock(), &report)
      .map_err(io::Error::from)
      .and_then(|()| writeln!(io::stdout()));
    if let Err(err) = written {
      eprintln_safe!("Error: cannot write the report: {err}");
      return ExitCode::FAILURE;
    }
  }
  if !report.success() {
    return ExitCode::FAILURE;
  }
  if cli.kill
    && let Err(err) = kill(getppid(), Signal::SIGHUP)
  {
    eprintln_safe!("Error: cannot close the terminal: {err}");
    return ExitCode::FAILURE;
  }
  ExitCode::SUCCESS
}

/// Why nothing was done.
enum Failure {
  Usage(String),
  Operation(String),
}

impl From<String> for Failure {
  fn from(message: String) -> Self {
    Self::Operation(message)
  }
}

fn usage(message: &str) -> Failure {
  Failure::Usage(message.to_string())
}

fn usage_error(message: &str) -> ExitCode {
  let _ = Cli::command()
    .error(ErrorKind::ArgumentConflict, message)
    .print();
  ExitCode::from(USAGE_ERROR)
}

fn print_completions(shell: Shell) -> ExitCode {
  let mut content = Vec::new();
  clap_complete::generate(shell, &mut Cli::command(), APP_NAME, &mut content);
  match io::stdout().write_all(&content) {
    Ok(()) => ExitCode::SUCCESS,
    Err(err) => {
      eprintln_safe!("Error: {err}");
      ExitCode::FAILURE
    }
  }
}

/// What the window shows at the end.
fn describe(result: &Result<Report, Failure>) -> Outcome {
  let report = match result {
    Ok(report) => report,
    Err(Failure::Usage(message) | Failure::Operation(message)) => {
      return Outcome {
        headline: format!("Error: {message}"),
        ..Outcome::default()
      };
    }
  };
  let path = |path: &str| printable(Path::new(path));
  let problems = report.failed.iter().chain(&report.skipped);
  let headline = match report.summary.as_str() {
    "" if report.success() => "Nothing to do.",
    "" => "Nothing was done.",
    summary => summary,
  };
  Outcome {
    success: report.success(),
    headline: headline.to_string(),
    processed: report
      .processed
      .iter()
      .map(|item| path(&item.path))
      .collect(),
    problems: problems
      .map(|problem| format!("{}: {}", path(&problem.path), problem.reason))
      .collect(),
    warnings: report.warnings.clone(),
  }
}

fn refuse_superuser() -> Result<(), String> {
  if sys_checks::is_superuser() {
    return Err(format!(
      "{APP_NAME} only runs as root to wipe block devices. Aborted!"
    ));
  }
  Ok(())
}

fn run(cli: &Cli, ui: UiMode) -> Result<Report, Failure> {
  let mut report = Report {
    dry_run: cli.dry_run,
    ..Report::default()
  };
  let options = RunOptions {
    shred: ShredOptions {
      passes: cli.iterations.unwrap_or(DEFAULT_FILE_PASSES),
      verify: cli.verify,
      force: cli.force,
      keep: cli.keep,
    },
    ui,
    confirm: cli.confirm,
    dry_run: cli.dry_run,
  };

  if let Some(dir) = &cli.free_space {
    refuse_superuser()?;
    if confirmed(&options, "Overwrite all free space?", &mut report) {
      let passes = cli.iterations.unwrap_or(1);
      free_space::wipe(dir, passes, cli.dry_run, options.ui.window(), &mut report);
      let size = report::human_size(report.bytes());
      let done = if cli.dry_run {
        "Dry run: free space to overwrite"
      } else {
        "Overwritten"
      };
      report.summarize(&format!("{done}: {size}."));
    }
    return Ok(report);
  }

  let mounts = read_mounts().map_err(|err| format!("cannot read the mount table: {err}"))?;
  if cli.trash {
    refuse_superuser()?;
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let data_home = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    let uid = getuid().as_raw();
    let dirs = trash_utils::trash_dirs(home.as_deref(), data_home.as_deref(), &mounts, uid);
    empty_trash(&dirs, &mounts, &options, &mut report);
    return Ok(report);
  }

  println_safe!("{SPACE}Scanning file(s)...");
  let mut collector = Collector::new(&mounts, sys_checks::home_dirs(), &mut report);
  for input in &cli.targets {
    collector.add_input(input);
  }
  let targets = collector.finish();

  if targets.devices.is_empty() {
    if cli.mode.is_some() {
      return Err(usage("--mode only applies to block devices"));
    }
    refuse_superuser()?;
    if !targets.is_empty() {
      destroy(&targets, &options, &mut report);
    }
    return Ok(report);
  }

  if !(targets.files.is_empty() && targets.links.is_empty() && targets.directories.is_empty()) {
    return Err(usage(
      "block devices cannot be combined with files or folders",
    ));
  }
  if cli.keep || cli.force {
    return Err(usage("--keep and --force do not apply to block devices"));
  }
  let discard = matches!(cli.mode, Some(cli::CliDiskMode::Discard));
  if discard && (cli.verify || cli.iterations.is_some()) {
    return Err(usage("--verify and --iterations require --mode overwrite"));
  }
  let wipe_options = WipeOptions {
    mode: cli.mode.map(Into::into),
    passes: cli.iterations,
    verify: cli.verify,
    dry_run: cli.dry_run,
  };
  wipe_devices(&targets.devices, &wipe_options, &options.ui, &mut report);
  Ok(report)
}
