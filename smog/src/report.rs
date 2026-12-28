//! Result of an operation: what was destroyed, what failed and what was left alone.

use std::fmt::Display;
use std::io;
use std::path::Path;

use serde::Serialize;

use crate::config::SPACE;
use crate::icons::Icon;
use crate::output::{green, printable, red, yellow};
use crate::println_safe;

#[derive(Debug, Serialize)]
pub struct Item {
  pub path: String,
  pub bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct Problem {
  pub path: String,
  pub reason: String,
}

/// Serialized as is by `--json`; paths that are not UTF-8 are shown with replacement characters.
#[derive(Debug, Default, Serialize)]
pub struct Report {
  pub dry_run: bool,
  pub canceled: bool,
  /// Files and devices overwritten (or that would be, in a dry run).
  pub processed: Vec<Item>,
  /// Symbolic links and other entries without content that were removed.
  pub unlinked: Vec<String>,
  pub directories_removed: usize,
  pub failed: Vec<Problem>,
  pub skipped: Vec<Problem>,
  pub warnings: Vec<String>,
  /// Closing line, shown by the window.
  #[serde(skip)]
  pub summary: String,
}

impl Report {
  pub fn success(&self) -> bool {
    !self.canceled && self.failed.is_empty() && self.skipped.is_empty()
  }

  pub fn process(&mut self, path: &Path, bytes: u64) {
    self.processed.push(Item {
      path: path.to_string_lossy().into_owned(),
      bytes,
    });
  }

  pub fn unlink(&mut self, path: &Path) {
    self.unlinked.push(path.to_string_lossy().into_owned());
  }

  pub fn fail(&mut self, path: &Path, reason: impl Display) {
    show(Icon::Error, &red(format!("{}: {reason}", printable(path))));
    self.failed.push(problem(path, reason));
  }

  /// Records a failed operation; one stopped by the user also counts as canceled.
  pub fn fail_io(&mut self, path: &Path, err: &io::Error) {
    self.canceled |= err.kind() == io::ErrorKind::Interrupted;
    self.fail(path, err);
  }

  pub fn skip(&mut self, path: &Path, reason: impl Display) {
    show(
      Icon::Warning,
      &yellow(format!("skipped {}: {reason}", printable(path))),
    );
    self.skipped.push(problem(path, reason));
  }

  pub fn warn(&mut self, message: impl Display) {
    show(Icon::Warning, &yellow(&message));
    self.warnings.push(message.to_string());
  }

  pub fn cancel(&mut self, message: &str) {
    show(Icon::Warning, &yellow(message));
    self.canceled = true;
  }

  pub fn bytes(&self) -> u64 {
    self.processed.iter().map(|item| item.bytes).sum()
  }

  /// Prints the closing line: `done` when everything worked, the problem counts otherwise.
  pub fn summarize(&mut self, done: &str) {
    if self.success() {
      self.summary = done.to_string();
      show(Icon::Check, &green(done));
    } else {
      let canceled = if self.canceled { ", canceled" } else { "" };
      let problems = format!(
        "{} failed, {} skipped{canceled}.",
        self.failed.len(),
        self.skipped.len()
      );
      self.summary = format!("Incomplete: {done} {problems}");
      show(Icon::Warning, &yellow(&self.summary));
    }
  }
}

fn problem(path: &Path, reason: impl Display) -> Problem {
  Problem {
    path: path.to_string_lossy().into_owned(),
    reason: reason.to_string(),
  }
}

pub fn show(icon: Icon, text: &str) {
  println_safe!("{SPACE}{icon} {text}");
}

pub fn human_size(bytes: u64) -> String {
  indicatif::HumanBytes(bytes).to_string()
}
