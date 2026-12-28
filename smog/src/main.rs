mod clean;
mod cli;
mod config;
mod disk;
mod file_utils;
mod free_space;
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
mod zenity;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};
use nix::sys::signal::{Signal, kill};
use nix::unistd::{getppid, getuid};

use crate::clean::{
  DEFAULT_FILE_PASSES, RunOptions, UiMode, confirmed, destroy, empty_trash, wipe_devices,
};
use crate::cli::Cli;
use crate::config::{APP_NAME, SPACE, credits_string};
use crate::disk::WipeOptions;
use crate::mounts::read_mounts;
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
  if cli.man || cli.completions.is_some() {
    return print_generated(&cli);
  }
  if cli.json {
    output::send_messages_to_stderr();
  }

  let ui = UiMode::from_env();
  if ui == UiMode::Zenity && !sys_checks::binary_in_path("zenity") {
    eprintln_safe!("The following dependencies are missing: zenity");
    return ExitCode::FAILURE;
  }

  println_safe!("{SPACE}{APP_NAME} — Secure Data Erasure");
  let report = match run(&cli, ui) {
    Ok(report) => report,
    Err(message) => {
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

/// Prints the man page or a completion script.
fn print_generated(cli: &Cli) -> ExitCode {
  let mut command = Cli::command();
  let mut content = Vec::new();
  let rendered = match cli.completions {
    Some(shell) => {
      clap_complete::generate(shell, &mut command, APP_NAME, &mut content);
      Ok(())
    }
    None => clap_mangen::Man::new(command).render(&mut content),
  };
  match rendered.and_then(|()| io::stdout().write_all(&content)) {
    Ok(()) => ExitCode::SUCCESS,
    Err(err) => {
      eprintln_safe!("Error: {err}");
      ExitCode::FAILURE
    }
  }
}

fn usage_error(message: &str) -> ! {
  let _ = Cli::command()
    .error(ErrorKind::ArgumentConflict, message)
    .print();
  std::process::exit(i32::from(USAGE_ERROR))
}

fn refuse_superuser() -> Result<(), String> {
  if sys_checks::is_superuser() {
    return Err(format!(
      "{APP_NAME} only runs as root to wipe block devices. Aborted!"
    ));
  }
  Ok(())
}

fn run(cli: &Cli, ui: UiMode) -> Result<Report, String> {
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
      free_space::wipe(dir, cli.iterations.unwrap_or(1), cli.dry_run, &mut report);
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
      usage_error("--mode only applies to block devices");
    }
    refuse_superuser()?;
    if !targets.is_empty() {
      destroy(&targets, &options, &mut report);
    }
    return Ok(report);
  }

  if !(targets.files.is_empty() && targets.links.is_empty() && targets.directories.is_empty()) {
    usage_error("block devices cannot be combined with files or folders");
  }
  if cli.keep || cli.force {
    usage_error("--keep and --force do not apply to block devices");
  }
  let discard = matches!(cli.mode, Some(cli::CliDiskMode::Discard));
  if discard && (cli.verify || cli.iterations.is_some()) {
    usage_error("--verify and --iterations require --mode overwrite");
  }
  let wipe_options = WipeOptions {
    mode: cli.mode.map(Into::into),
    passes: cli.iterations,
    verify: cli.verify,
    dry_run: cli.dry_run,
  };
  wipe_devices(&targets.devices, &wipe_options, &mut report);
  Ok(report)
}
