//! Progress of a file, device or filesystem, in the terminal or in the window.

use std::io;
use std::time::{Duration, Instant};

use crate::config::{APP_NAME, SPACE};
use crate::gui::Handle;
use crate::output::{messages_are_on_terminal, orange};
use crate::shred::engine::stopped;
use crate::{print_safe, println_safe};

const REFRESH_INTERVAL: Duration = Duration::from_millis(100);
const BAR_WIDTH: usize = 10;

/// Progress line redrawn in place. Without a terminal only the final line is written.
pub struct ProgressLine {
  label: String,
  total: u64,
  done: u64,
  interactive: bool,
  last_draw: Option<Instant>,
}

impl ProgressLine {
  pub fn new(label: String, total: u64) -> Self {
    Self {
      label,
      total,
      done: 0,
      interactive: messages_are_on_terminal(),
      last_draw: None,
    }
  }

  pub fn advance(&mut self, bytes: u64) {
    self.done += bytes;
    if self.interactive
      && self
        .last_draw
        .is_none_or(|at| at.elapsed() >= REFRESH_INTERVAL)
    {
      print_safe!("\r{}", line(&self.label, percent(self.done, self.total)));
      self.last_draw = Some(Instant::now());
    }
  }

  pub fn finish(self) {
    let start = if self.last_draw.is_some() { "\r" } else { "" };
    println_safe!("{start}{}", completed_line(&self.label));
  }

  /// Leaves the partial line on screen so an error message starts on its own line.
  pub fn abandon(self) {
    if self.last_draw.is_some() {
      println_safe!("");
    }
  }
}

/// Progress of a long operation, which the user can stop by closing the window.
pub enum Progress<'a> {
  Line(ProgressLine),
  Window {
    handle: &'a Handle,
    label: String,
    total: u64,
    done: u64,
  },
}

impl<'a> Progress<'a> {
  pub fn new(window: Option<&'a Handle>, label: String, total: u64) -> Self {
    match window {
      None => Self::Line(ProgressLine::new(label, total)),
      Some(handle) => {
        handle.progress(&label, 0, total);
        Self::Window {
          handle,
          label,
          total,
          done: 0,
        }
      }
    }
  }

  /// Fails when the user closed the window.
  pub fn advance(&mut self, bytes: u64) -> io::Result<()> {
    match self {
      Self::Line(line) => line.advance(bytes),
      Self::Window {
        handle,
        label,
        total,
        done,
      } => {
        *done += bytes;
        handle.progress(label, *done, *total);
        if handle.canceled() {
          return Err(stopped());
        }
      }
    }
    Ok(())
  }

  /// Ends the progress of an operation that returned `result`.
  pub fn end<T>(self, result: &io::Result<T>) {
    if let Self::Line(line) = self {
      match result {
        Ok(_) => line.finish(),
        Err(_) => line.abandon(),
      }
    }
  }
}

fn percent(done: u64, total: u64) -> u8 {
  if total == 0 {
    return 100;
  }
  (u128::from(done) * 100 / u128::from(total)).min(100) as u8
}

fn line(label: &str, percent: u8) -> String {
  let filled = usize::from(percent) * BAR_WIDTH / 100;
  let bar = format!("{}{}", "▓".repeat(filled), "░".repeat(BAR_WIDTH - filled));
  format!("{SPACE}{}: {label} {bar}  {percent}%", orange(APP_NAME))
}

pub fn completed_line(label: &str) -> String {
  line(label, 100)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn percent_is_bounded() {
    assert_eq!(percent(1, 3), 33);
    assert_eq!(percent(9, 3), 100);
    assert_eq!(percent(0, 0), 100);
    assert_eq!(percent(u64::MAX, u64::MAX), 100);
  }

  #[test]
  fn completed_line_is_full() {
    assert_eq!(
      completed_line("file.txt"),
      "  smog: file.txt ▓▓▓▓▓▓▓▓▓▓  100%"
    );
  }
}
