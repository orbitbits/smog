//! Orchestration of file, trash and device destruction.

use std::collections::HashMap;
use std::fs;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use indicatif::{ProgressBar, ProgressStyle};
use nix::sys::statfs::{BTRFS_SUPER_MAGIC, FsType, statfs};
use rayon::ThreadPoolBuilder;
use rayon::prelude::*;

use crate::config::SPACE;
use crate::disk::{self, WipeOptions};
use crate::file_utils::{remove_directories, sync_parents};
use crate::gui::{Handle, Prompt};
use crate::mounts::Mount;
use crate::output::{printable, printable_name};
use crate::report::{Report, human_size};
use crate::shred::progress::{ProgressLine, completed_line};
use crate::shred::{ShredError, ShredOptions, shred_file, work_size};
use crate::sysfs::DeviceType;
use crate::targets::{Collector, FileTarget, Targets};
use crate::trash_utils::{SIZE_CACHE, TRASH_PARTS};
use crate::{print_safe, println_safe};

pub const DEFAULT_FILE_PASSES: u32 = 3;

/// Filesystems that write new data elsewhere instead of replacing the old blocks.
const COPY_ON_WRITE: [(FsType, &str); 4] = [
  (BTRFS_SUPER_MAGIC, "btrfs"),
  (FsType(0x2fc1_2fc1), "zfs"),
  (FsType(0xca45_1a4e), "bcachefs"),
  (FsType(0xf2f5_2010), "f2fs"),
];

#[derive(Debug, Clone)]
pub enum UiMode {
  Gui(Arc<Handle>),
  Indicatif,
  Standard,
}

impl UiMode {
  /// Interface chosen by the environment; `None` asks for the window, which does not exist yet.
  pub fn from_env() -> Option<Self> {
    let enabled = |name| std::env::var_os(name).is_some_and(|value| value == "1");
    if enabled("SMOG_USE_PROGRESSBAR") {
      Some(Self::Indicatif)
    } else if enabled("SMOG_USE_GUI") {
      None
    } else {
      Some(Self::Standard)
    }
  }

  pub fn window(&self) -> Option<&Handle> {
    match self {
      Self::Gui(handle) => Some(handle),
      Self::Indicatif | Self::Standard => None,
    }
  }
}

pub struct RunOptions {
  pub shred: ShredOptions,
  pub ui: UiMode,
  pub confirm: bool,
  pub dry_run: bool,
}

/// Asks for confirmation when `--confirm` was given.
pub fn confirmed(options: &RunOptions, question: &str, report: &mut Report) -> bool {
  if options.ui.window().is_some_and(Handle::canceled) {
    report.cancel("Operation canceled by the user.");
    return false;
  }
  if !options.confirm || options.dry_run {
    return true;
  }
  let accepted = match &options.ui {
    UiMode::Gui(window) => window.confirm(Prompt {
      title: question.to_string(),
      details: vec!["This action is irreversible.".to_string()],
      warnings: report.warnings.clone(),
      phrase: None,
      accept: "Destroy",
    }),
    UiMode::Indicatif | UiMode::Standard => {
      if !io::stdin().is_terminal() {
        report.cancel("Operation canceled: --confirm requires a terminal.");
        return false;
      }
      print_safe!("{SPACE}{question} [y/N]: ");
      let mut answer = String::new();
      io::stdin().read_line(&mut answer).is_ok()
        && matches!(
          answer.trim().to_ascii_lowercase().as_str(),
          "y" | "yes" | "s" | "sim"
        )
    }
  };
  if !accepted {
    report.cancel("Operation canceled by the user.");
  }
  accepted
}

pub fn wipe_devices(devices: &[PathBuf], options: &WipeOptions, ui: &UiMode, report: &mut Report) {
  for device in devices {
    if !disk::wipe_block_device(device, options, ui.window(), report) {
      break;
    }
  }
  let verb = if options.dry_run {
    "would be wiped"
  } else {
    "wiped"
  };
  report.summarize(&format!("{} device(s) {verb}.", report.processed.len()));
}

/// Destroys files, links and directories already collected.
pub fn destroy(targets: &Targets, options: &RunOptions, report: &mut Report) {
  warn_about_storage(&targets.files, report);

  if options.dry_run {
    preview(targets, options, report);
    return;
  }
  if !confirmed(options, "Permanently destroy these files?", report) {
    return;
  }

  shred_files(&targets.files, options, report);
  if !options.shred.keep && !report.canceled {
    for link in &targets.links {
      match fs::remove_file(link) {
        Ok(()) => report.unlink(link),
        Err(err) => report.fail(link, format!("cannot remove: {err}")),
      }
    }
    let files = targets.files.iter().map(|file| file.path.as_path());
    sync_parents(
      files.chain(targets.links.iter().map(PathBuf::as_path)),
      report,
    );
    remove_directories(&targets.directories, report);
  }

  let action = if options.shred.keep {
    "overwritten"
  } else {
    "overwritten and removed"
  };
  let verified = if options.shred.verify {
    ", last pass verified"
  } else {
    ""
  };
  report.summarize(&format!(
    "{} file(s) {action} ({}){verified}.",
    report.processed.len(),
    human_size(report.bytes())
  ));
}

fn preview(targets: &Targets, options: &RunOptions, report: &mut Report) {
  for file in &targets.files {
    println_safe!("{SPACE}{}  {}", printable(&file.path), human_size(file.len));
    report.process(&file.path, file.len);
  }
  if !options.shred.keep {
    for link in &targets.links {
      println_safe!("{SPACE}{}  (entry only)", printable(link));
      report.unlink(link);
    }
    report.directories_removed = targets.directories.len();
  }
  report.summarize(&format!(
    "Dry run: {} file(s) ({}), {} other entries and {} directories. Nothing was changed.",
    targets.files.len(),
    human_size(report.bytes()),
    report.unlinked.len(),
    report.directories_removed
  ));
}

/// Empties the given trash directories, keeping their structure.
pub fn empty_trash(dirs: &[PathBuf], mounts: &[Mount], options: &RunOptions, report: &mut Report) {
  let mut collector = Collector::new(mounts, Vec::new(), report);
  for dir in dirs {
    for part in TRASH_PARTS {
      let part = dir.join(part);
      if fs::symlink_metadata(&part).is_ok_and(|meta| meta.is_dir()) {
        collector.add_tree(&part, false);
      }
    }
    let cache = dir.join(SIZE_CACHE);
    if fs::symlink_metadata(&cache).is_ok_and(|meta| meta.is_file()) {
      collector.add_path(&cache);
    }
  }
  let targets = collector.finish();
  if targets.is_empty() {
    report.summarize("Trash is already empty.");
    return;
  }
  destroy(&targets, options, report);
}

/// Overwriting is only meaningful when the storage replaces the old data in place.
fn warn_about_storage(files: &[FileTarget], report: &mut Report) {
  let by_device: HashMap<u64, &FileTarget> = files.iter().map(|file| (file.dev, file)).collect();
  for (device, file) in by_device {
    let fs_type = statfs(&file.path).ok().map(|stat| stat.filesystem_type());
    let place = printable(file.path.parent().unwrap_or(&file.path));
    if let Some((_, name)) = COPY_ON_WRITE
      .iter()
      .find(|(magic, _)| Some(*magic) == fs_type)
    {
      report.warn(format!(
        "{place} is on {name}, which does not overwrite in place: old data may remain."
      ));
    } else if disk::storage_of(device) == DeviceType::Ssd {
      report.warn(format!(
        "{place} is on an SSD, which may keep copies overwriting cannot reach."
      ));
    }
  }

  let linked = files.iter().filter(|file| file.links > 1).count();
  if linked > 0 {
    report.warn(format!(
      "{linked} file(s) have other hard links: the content is destroyed under every name."
    ));
  }
}

/// Parallel writes also pay off on rotational disks, where the kernel groups the syncs of
/// several files into one.
fn thread_count() -> usize {
  std::env::var("SMOG_THREADS")
    .ok()
    .and_then(|value| value.parse().ok())
    .filter(|threads| *threads > 0)
    .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from))
}

fn shred_files(files: &[FileTarget], options: &RunOptions, report: &mut Report) {
  match files {
    [] => {}
    [file] if matches!(options.ui, UiMode::Standard) => shred_single(file, options, report),
    _ => shred_batch(files, options, report),
  }
}

fn shred_single(file: &FileTarget, options: &RunOptions, report: &mut Report) {
  let total = work_size(file.len, options.shred.passes);
  let mut progress = ProgressLine::new(printable_name(&file.path), total);
  let result = shred_file(file, &options.shred, &mut Vec::new(), &mut |bytes| {
    progress.advance(bytes);
    Ok(())
  });
  match result {
    Ok(()) => {
      progress.finish();
      report.process(&file.path, file.len);
    }
    Err(err) => {
      progress.abandon();
      report.fail(&file.path, err);
    }
  }
}

fn shred_batch(files: &[FileTarget], options: &RunOptions, report: &mut Report) {
  let pool = match ThreadPoolBuilder::new().num_threads(thread_count()).build() {
    Ok(pool) => pool,
    Err(err) => {
      report.cancel(&format!("Cannot start the worker threads: {err}"));
      return;
    }
  };
  let ui = BatchUi::new(&options.ui, files.len());
  let window = options.ui.window();
  let total = files
    .iter()
    .map(|file| work_size(file.len, options.shred.passes))
    .sum();
  let done = AtomicU64::new(0);
  let canceled = AtomicBool::new(false);
  let state = Mutex::new((ui, report));
  pool.install(|| {
    files.par_iter().for_each_init(Vec::new, |buffer, file| {
      if window.is_some_and(Handle::canceled) {
        canceled.store(true, Ordering::Relaxed);
        return;
      }
      let result = shred_file(file, &options.shred, buffer, &mut |bytes| {
        if let Some(window) = window {
          let done = done.fetch_add(bytes, Ordering::Relaxed) + bytes;
          window.progress(&printable(&file.path), done, total);
        }
        Ok(())
      });
      let mut guard = state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
      let (ui, report) = &mut *guard;
      ui.file_done(file, result, report);
    });
  });

  let (ui, report) = state
    .into_inner()
    .unwrap_or_else(|poisoned| poisoned.into_inner());
  ui.finish();
  if canceled.load(Ordering::Relaxed) {
    report.cancel("Window closed: the remaining files were not touched.");
  }
}

enum BatchUi {
  Lines,
  Bar(ProgressBar),
  /// The window follows the bytes written and lists the files at the end.
  Window,
}

impl BatchUi {
  fn new(mode: &UiMode, total: usize) -> Self {
    match mode {
      UiMode::Standard => Self::Lines,
      UiMode::Indicatif => {
        let template =
          "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} files";
        let style = ProgressStyle::with_template(template)
          .unwrap_or_else(|_| ProgressStyle::default_bar())
          .progress_chars("#>-");
        Self::Bar(ProgressBar::new(total as u64).with_style(style))
      }
      UiMode::Gui(_) => Self::Window,
    }
  }

  /// Records the result of a file.
  fn file_done(&self, file: &FileTarget, result: Result<(), ShredError>, report: &mut Report) {
    let success = result.is_ok();
    let record = || match result {
      Ok(()) => report.process(&file.path, file.len),
      Err(err) => report.fail(&file.path, err),
    };
    match self {
      Self::Lines => {
        record();
        if success {
          println_safe!("{}", completed_line(&printable_name(&file.path)));
        }
      }
      Self::Bar(bar) => {
        bar.suspend(record);
        bar.inc(1);
      }
      Self::Window => record(),
    }
  }

  fn finish(self) {
    if let Self::Bar(bar) = self {
      bar.finish();
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::symlink;

  // The binary is never run with --trash in tests: it would also reach the trash of the volumes
  // mounted on this machine.
  #[test]
  fn trash_removes_data_and_metadata_once_and_spares_link_targets() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside");
    fs::create_dir_all(outside.join("empty")).unwrap();
    let trash = dir.path().join("Trash");
    for part in TRASH_PARTS {
      fs::create_dir_all(trash.join(part)).unwrap();
    }
    fs::create_dir(trash.join("files/folder")).unwrap();
    fs::write(trash.join("files/folder/a"), "x").unwrap();
    fs::write(trash.join("info/folder.trashinfo"), "Path=/secret").unwrap();
    fs::write(trash.join(SIZE_CACHE), "1 2 folder").unwrap();
    symlink(&outside, trash.join("files/link")).unwrap();

    let options = RunOptions {
      shred: ShredOptions {
        passes: 1,
        verify: false,
        force: false,
        keep: false,
      },
      ui: UiMode::Standard,
      confirm: false,
      dry_run: false,
    };
    let mut report = Report::default();
    empty_trash(&[trash.clone(), trash.clone()], &[], &options, &mut report);

    assert!(report.success(), "{report:?}");
    assert_eq!(report.processed.len(), 3);
    for part in TRASH_PARTS {
      assert_eq!(fs::read_dir(trash.join(part)).unwrap().count(), 0);
    }
    assert!(!trash.join(SIZE_CACHE).exists());
    assert!(outside.join("empty").exists());
  }
}
