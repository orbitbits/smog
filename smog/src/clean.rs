use crate::config::{APP_NAME, SPACE};
/// Clean operations for secure file and trash deletion.
/// Handles UI selection, file collection and secure erase orchestration.
use crate::disk::{self, WipeMode};
use crate::icons::{Icon, IconType};
use crate::sys_checks::ignore_superuser;
use glob::glob;
use indicatif::{ProgressBar, ProgressStyle};
use nix::sys::signal::{Signal, kill};
use nix::unistd::getppid;
use owo_colors::OwoColorize;
use rayon::ThreadPoolBuilder;
use rayon::prelude::*;
use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use walkdir::WalkDir;

use crate::file_utils::delete_folders_empty;
use crate::shred;
use crate::shred::progress::{ProgressMode, create_completed_progress_line};
use crate::trash_utils::{take_all_trash_cans, trash_roots};
use crate::{eprintln_safe, println_safe};

static RAYON_INIT: OnceLock<()> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UiMode {
  Zenity,
  Indicatif,
  Standard,
}

fn init_thread_pool() {
  RAYON_INIT.get_or_init(|| {
    let n_threads = std::env::var("SMOG_THREADS")
      .ok()
      .and_then(|v| v.parse::<usize>().ok())
      .unwrap_or_else(num_cpus::get);
    let _ = ThreadPoolBuilder::new()
      .num_threads(n_threads)
      .build_global();
  });
}

fn env_flag(name: &str) -> bool {
  std::env::var(name).ok().map(|v| v == "1").unwrap_or(false)
}

fn ui_mode() -> UiMode {
  if env_flag("SMOG_USE_PROGRESSBAR") {
    UiMode::Indicatif
  } else if env_flag("SMOG_USE_ZENITY") {
    UiMode::Zenity
  } else {
    UiMode::Standard
  }
}

fn extra_passes(iterations: &str) -> u32 {
  iterations.parse::<u32>().unwrap_or(0)
}

fn shred_options(iterations: &str, ui_mode: UiMode) -> shred::ShredOptions {
  let progress_mode = match ui_mode {
    UiMode::Zenity => ProgressMode::Silent,
    UiMode::Indicatif => ProgressMode::Indicatif,
    UiMode::Standard => ProgressMode::Standard,
  };

  shred::ShredOptions {
    extra_passes: extra_passes(iterations),
    use_gutmann: true,
    progress_mode,
  }
}

fn show_confirmation_dialog(message: &str) -> bool {
  let output = Command::new("zenity")
    .arg("--question")
    .arg(format!("--title={} - Confirmation", APP_NAME))
    .arg(format!("--text={message}"))
    .arg("--width=500")
    .output();

  match output {
    Ok(result) => result.status.success(),
    Err(_) => {
      eprintln_safe!("Failed to execute zenity. Make sure zenity is installed.");
      false
    }
  }
}

fn show_confirmation_prompt(message: &str) -> bool {
  if !atty::is(atty::Stream::Stdin) {
    return false;
  }

  print!("{SPACE}{message} [y/N]: ");
  let _ = io::stdout().flush();

  let mut answer = String::new();
  if io::stdin().read_line(&mut answer).is_err() {
    return false;
  }

  matches!(
    answer.trim().to_ascii_lowercase().as_str(),
    "y" | "yes" | "s" | "sim"
  )
}

fn confirm_or_return(
  confirm: bool,
  ui_mode: UiMode,
  zenity_message: &str,
  tty_message: &str,
) -> bool {
  if !confirm {
    return true;
  }

  match ui_mode {
    UiMode::Zenity => show_confirmation_dialog(zenity_message),
    UiMode::Indicatif | UiMode::Standard => show_confirmation_prompt(tty_message),
  }
}

fn collect_files_from_tree(dir: &Path) -> Vec<PathBuf> {
  WalkDir::new(dir)
    .into_iter()
    .filter_map(|entry| entry.ok())
    .filter(|entry| entry.file_type().is_file())
    .map(|entry| entry.path().to_path_buf())
    .collect()
}

fn is_glob_pattern(value: &str) -> bool {
  value
    .chars()
    .any(|c| matches!(c, '*' | '?' | '[' | ']' | '{' | '}'))
}

fn dedupe_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
  let mut seen = HashSet::new();
  let mut unique = Vec::new();

  for path in paths {
    let key = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    if seen.insert(key) {
      unique.push(path);
    }
  }

  unique
}

#[derive(Default)]
struct ResolvedTargets {
  files: Vec<PathBuf>,
  directories: Vec<PathBuf>,
  block_devices: Vec<PathBuf>,
}

fn collect_target(
  path: &Path,
  files: &mut Vec<PathBuf>,
  directories: &mut Vec<PathBuf>,
  devices: &mut Vec<PathBuf>,
) {
  if path.is_dir() {
    files.extend(collect_files_from_tree(path));
    directories.push(path.to_path_buf());
  } else if disk::is_block_device(path) {
    devices.push(path.to_path_buf());
  } else if path.is_file() {
    files.push(path.to_path_buf());
  }
}

fn resolve_targets(inputs: &[String]) -> ResolvedTargets {
  let mut files = Vec::new();
  let mut directories = Vec::new();
  let mut block_devices = Vec::new();

  for input in inputs {
    let literal_path = Path::new(input);

    if literal_path == Path::new("/") {
      println_safe!(
        "{SPACE}{} {}",
        Icon::new(IconType::Warning),
        "Refusing to process '/'.".yellow()
      );
      continue;
    }

    if literal_path.exists() {
      collect_target(
        literal_path,
        &mut files,
        &mut directories,
        &mut block_devices,
      );
      continue;
    }

    if !is_glob_pattern(input) {
      println_safe!(
        "{SPACE}{} {}",
        Icon::new(IconType::Warning),
        format!("Path not found: {input}").yellow()
      );
      continue;
    }

    let mut found_match = false;
    match glob(input) {
      Ok(matches) => {
        for matched_path in matches.flatten() {
          found_match = true;
          if matched_path == Path::new("/") {
            println_safe!(
              "{SPACE}{} {}",
              Icon::new(IconType::Warning),
              "Refusing to process '/'.".yellow()
            );
            continue;
          }

          collect_target(
            &matched_path,
            &mut files,
            &mut directories,
            &mut block_devices,
          );
        }
      }
      Err(_) => {
        println_safe!(
          "{SPACE}{} {}",
          Icon::new(IconType::Warning),
          format!("Invalid glob pattern: {input}").yellow()
        );
        continue;
      }
    }

    if !found_match {
      println_safe!(
        "{SPACE}{} {}",
        Icon::new(IconType::Warning),
        format!("No files match pattern: {input}").yellow()
      );
    }
  }

  ResolvedTargets {
    files: dedupe_paths(files),
    directories: dedupe_paths(directories),
    block_devices: dedupe_paths(block_devices),
  }
}

fn shred_file_path(path: &Path, options: &shred::ShredOptions) -> bool {
  path
    .to_str()
    .map(|filepath| shred::shred_file_with_options(filepath, APP_NAME, options.clone()))
    .unwrap_or(false)
}

fn batch_shred_options(iterations: &str) -> shred::ShredOptions {
  shred::ShredOptions {
    progress_mode: ProgressMode::Silent,
    ..shred_options(iterations, UiMode::Standard)
  }
}

fn create_total_files_progress_bar(total_files: usize) -> ProgressBar {
  let pb = ProgressBar::new(total_files as u64);
  let style = ProgressStyle::default_bar()
    .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} files")
    .unwrap_or_else(|_| ProgressStyle::default_bar())
    .progress_chars("#>-");
  pb.set_style(style);
  pb
}

fn run_parallel_shred<F>(files: &[PathBuf], options: &shred::ShredOptions, on_processed: F) -> usize
where
  F: Fn(&Path, bool) + Sync + Send,
{
  let success_count = AtomicUsize::new(0);

  files.par_iter().for_each(|path| {
    let success = shred_file_path(path, options);
    if success {
      success_count.fetch_add(1, Ordering::Relaxed);
    }
    on_processed(path, success);
  });

  success_count.load(Ordering::Relaxed)
}

fn shred_files_standard_parallel(files: &[PathBuf], iterations: &str) -> usize {
  let options = batch_shred_options(iterations);
  run_parallel_shred(files, &options, |path, success| {
    if success {
      let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .or_else(|| path.to_str())
        .unwrap_or("unknown");
      println_safe!("{}", create_completed_progress_line(APP_NAME, filename));
    }
  })
}

fn shred_files_indicatif_parallel(files: &[PathBuf], iterations: &str) -> usize {
  let options = batch_shred_options(iterations);
  let progress_bar = create_total_files_progress_bar(files.len());
  let progress_bar_for_workers = progress_bar.clone();

  let success = run_parallel_shred(files, &options, move |_path, _success| {
    progress_bar_for_workers.inc(1);
  });

  progress_bar.finish_with_message(format!(
    "Completed! {}/{} file(s)",
    files.len(),
    files.len()
  ));
  success
}

fn shred_files_with_zenity_parallel(
  files: &[PathBuf],
  iterations: &str,
  progress_title: &str,
) -> usize {
  let total = files.len();
  let mut zenity = Command::new("zenity")
    .arg("--progress")
    .arg(format!("--title={} - {}", APP_NAME, progress_title))
    .arg("--text=Starting...")
    .arg("--percentage=0")
    .arg("--auto-close")
    .arg("--width=700")
    .arg("--height=120")
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .spawn()
    .ok();

  let mut zenity_stdin = zenity.as_mut().and_then(|child| child.stdin.take());
  let options = batch_shred_options(iterations);
  let (tx, rx) = mpsc::channel();
  let files_owned = files.to_vec();

  thread::scope(|scope| {
    scope.spawn(move || {
      files_owned.par_iter().for_each_with(tx, |sender, file| {
        let success = shred_file_path(file, &options);
        let _ = sender.send((file.clone(), success));
      });
    });

    let mut success_count = 0usize;
    let mut processed_files = Vec::with_capacity(total);

    for (index, (file, success)) in rx.into_iter().enumerate() {
      let percent = (index + 1)
        .saturating_mul(100)
        .checked_div(total)
        .unwrap_or(100)
        .min(100);

      let file_str = file.to_str().unwrap_or("");
      let message = format!("[# {}/{}] {}", index + 1, total, file_str);

      let mut zenity_unavailable = false;
      if let (Some(child), Some(stdin)) = (zenity.as_mut(), zenity_stdin.as_mut()) {
        let _ = writeln!(stdin, "# {message}");
        let _ = writeln!(stdin, "{percent}");
        let _ = stdin.flush();

        if let Some(status) = child.try_wait().ok().flatten()
          && !status.success()
        {
          zenity_unavailable = true;
        }
      }

      if zenity_unavailable {
        zenity_stdin = None;
        zenity = None;
      }

      if success {
        success_count += 1;
        processed_files.push(message);
      }
    }

    if let (Some(mut child), Some(mut stdin)) = (zenity, zenity_stdin) {
      let _ = writeln!(stdin, "# Completed! {} file(s) processed.", total);
      let _ = writeln!(stdin, "100");
      let _ = stdin.flush();

      if child.wait().ok().is_some_and(|status| status.success()) {
        let list = processed_files.join("\n");
        if let Ok(mut summary) = Command::new("zenity")
          .arg("--text-info")
          .arg(format!("--title={APP_NAME}\nFiles that turned to ashes:"))
          .arg("--width=700")
          .arg("--height=350")
          .arg("--font=Monospace 10")
          .arg("--ok-label=Understood")
          .arg("--cancel-label=Exit")
          .stdin(Stdio::piped())
          .spawn()
        {
          if let Some(summary_stdin) = summary.stdin.as_mut() {
            let _ = summary_stdin.write_all(list.as_bytes());
          }
          let _ = summary.wait();
        }
      }
    }

    success_count
  })
}

fn shred_files(files: &[PathBuf], iterations: &str, ui_mode: UiMode) -> usize {
  if files.is_empty() {
    return 0;
  }

  match ui_mode {
    UiMode::Zenity => shred_files_with_zenity_parallel(files, iterations, "Progress"),
    UiMode::Indicatif => shred_files_indicatif_parallel(files, iterations),
    UiMode::Standard if files.len() == 1 => {
      let options = shred_options(iterations, UiMode::Standard);
      usize::from(shred_file_path(&files[0], &options))
    }
    UiMode::Standard => shred_files_standard_parallel(files, iterations),
  }
}

fn print_canceled() {
  println_safe!(
    "{SPACE}{} {}",
    Icon::new(IconType::Warning),
    "Operation canceled by the user.".yellow()
  );
}

fn finish(close_term: bool) {
  if close_term {
    let _ = kill(getppid(), Signal::SIGHUP);
  }
}

pub fn clean_paths(
  objs: &[String],
  iterations: Option<&str>,
  mode: Option<WipeMode>,
  close_term: bool,
  confirm: bool,
) {
  init_thread_pool();
  let ui_mode = ui_mode();

  println_safe!("{SPACE}Scanning file(s)...");
  let resolved = resolve_targets(objs);
  if resolved.files.is_empty()
    && resolved.directories.is_empty()
    && resolved.block_devices.is_empty()
  {
    println_safe!(
      "{SPACE}{} {}",
      Icon::new(IconType::Warning),
      "No valid target found.".yellow()
    );
    return;
  }

  if !resolved.block_devices.is_empty() {
    if !resolved.files.is_empty() || !resolved.directories.is_empty() {
      println_safe!(
        "{SPACE}{} {}",
        Icon::new(IconType::Warning),
        "Do not mix block devices with file/folder targets in the same command.".yellow()
      );
      return;
    }

    let mut completed = 0usize;
    for device in resolved.block_devices {
      match disk::wipe_block_device(&device, mode, iterations) {
        Ok(true) => completed += 1,
        Ok(false) => return,
        Err(err) => {
          println_safe!(
            "{SPACE}{} {}",
            Icon::new(IconType::Error),
            format!("Disk wipe failed for {}: {err}", device.display()).red()
          );
          return;
        }
      }
    }

    println_safe!(
      "{SPACE}{} {}",
      Icon::new(IconType::Check),
      format!("{completed} device(s) securely wiped.").green()
    );
    finish(close_term);
    return;
  }

  ignore_superuser(&format!(
    "{} cannot be run with superuser (root) with ID 0. Aborted!",
    APP_NAME
  ));

  let confirmed = confirm_or_return(
    confirm,
    ui_mode,
    "Want to permanently delete the file(s) SECURELY?\nWARNING!!! THIS ACTION IS IRREVERSIBLE IF YOU CLICK \"YES\"!",
    "Are you sure you want to proceed with the operation?",
  );
  if !confirmed {
    print_canceled();
    return;
  }

  let file_iterations = iterations.unwrap_or("3");
  let count = shred_files(&resolved.files, file_iterations, ui_mode);
  for directory in resolved.directories {
    let _ = delete_folders_empty(&directory, false);
  }

  println_safe!(
    "{SPACE}{} {} {}",
    Icon::new(IconType::Check),
    count.to_string().green(),
    "file(s) securely deleted. No traces.".green()
  );
  finish(close_term);
}

pub fn clean_trash(iterations: &str, close_term: bool, confirm: bool) {
  init_thread_pool();
  let ui_mode = ui_mode();

  let confirmed = confirm_or_return(
    confirm,
    ui_mode,
    "Do you want to empty the trash securely?\nAll files will be permanently destroyed!",
    "Are you sure you want to proceed with the operation?",
  );
  if !confirmed {
    print_canceled();
    return;
  }

  let list_trash = trash_roots();
  if list_trash.is_empty() {
    println_safe!(
      "{SPACE}{} {}",
      Icon::new(IconType::Warning),
      "Trash is already empty. :)".green()
    );
    return;
  }

  println_safe!("{SPACE}Scanning trash directories...");

  let trash_user = dirs::data_local_dir()
    .unwrap_or_else(|| {
      PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| String::from("~")))
        .join(".local/share")
    })
    .join("Trash/files");

  let mut all_files = Vec::new();
  if trash_user.exists() {
    all_files.extend(collect_files_from_tree(&trash_user));
  }

  let trash_cans = take_all_trash_cans(&list_trash);
  for trash_path in &trash_cans {
    all_files.extend(collect_files_from_tree(trash_path));
  }

  if all_files.is_empty() {
    println_safe!(
      "{SPACE}{} {}",
      Icon::new(IconType::Warning),
      "Trash is already empty. :)".green()
    );
    return;
  }

  let success = Some(shred_files(&all_files, iterations, ui_mode));

  let Some(count) = success else {
    print_canceled();
    return;
  };

  if trash_user.exists() {
    let _ = delete_folders_empty(&trash_user, true);
  }
  for trash_path in &trash_cans {
    let _ = delete_folders_empty(trash_path, true);
  }

  println_safe!(
    "{SPACE}{} {} {}",
    Icon::new(IconType::Check),
    count.to_string().green(),
    "file(s) securely deleted. No traces.".green()
  );

  finish(close_term);
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_collect_files_from_tree() {
    let path = Path::new("/tmp");
    let _files = collect_files_from_tree(path);
  }

  #[test]
  fn test_extra_passes_parse() {
    assert_eq!(extra_passes("4"), 4);
    assert_eq!(extra_passes("invalid"), 0);
  }
}
