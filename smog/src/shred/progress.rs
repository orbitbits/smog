//! Progress rendering for secure shredding.

use crate::SPACE;
use indicatif::{ProgressBar, ProgressStyle};
use owo_colors::OwoColorize;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressMode {
  #[default]
  Standard,
  Indicatif,
  Silent,
}

pub struct ProgressReporter {
  app_name: String,
  filename: String,
  total_bytes: u64,
  bar_width: usize,
  mode: ProgressMode,
  indicatif: Option<ProgressBar>,
}

impl ProgressReporter {
  pub fn new(app_name: &str, filename: &str, total_bytes: u64, mode: ProgressMode) -> Self {
    let indicatif = match mode {
      ProgressMode::Indicatif => {
        let pb = ProgressBar::new(total_bytes);
        let style = ProgressStyle::default_bar()
          .template(
            "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} {percent:3}% {msg}",
          )
          .unwrap_or_else(|_| ProgressStyle::default_bar())
          .progress_chars("#>-");
        pb.set_style(style);
        pb.set_message(filename.to_string());
        Some(pb)
      }
      _ => None,
    };

    Self {
      app_name: app_name.to_string(),
      filename: filename.to_string(),
      total_bytes,
      bar_width: 10,
      mode,
      indicatif,
    }
  }

  pub fn update(&self, bytes_done: u64) {
    match self.mode {
      ProgressMode::Standard => display_standard_progress(
        &self.app_name,
        &self.filename,
        bytes_done,
        self.total_bytes,
        self.bar_width,
      ),
      ProgressMode::Indicatif => {
        if let Some(pb) = &self.indicatif {
          pb.set_position(bytes_done.min(self.total_bytes));
        }
      }
      ProgressMode::Silent => {}
    }
  }

  pub fn finish(&self) {
    match self.mode {
      ProgressMode::Standard => {
        println!();
      }
      ProgressMode::Indicatif => {
        if let Some(pb) = &self.indicatif {
          pb.finish_and_clear();
        }
      }
      ProgressMode::Silent => {}
    }
  }
}

pub fn create_progress_bar(bytes_done: u64, total_bytes: u64, bar_width: usize) -> String {
  if total_bytes == 0 {
    return "░".repeat(bar_width);
  }

  let progress = (bytes_done as f64 / total_bytes as f64).clamp(0.0, 1.0);
  let filled_count = ((progress * bar_width as f64) as usize).min(bar_width);
  format!(
    "{}{}",
    "▓".repeat(filled_count),
    "░".repeat(bar_width - filled_count)
  )
}

pub fn calculate_percent(bytes_done: u64, total_bytes: u64) -> u32 {
  if total_bytes == 0 {
    return 0;
  }

  ((bytes_done as f64 / total_bytes as f64) * 100.0)
    .round()
    .clamp(0.0, 100.0) as u32
}

pub fn create_completed_progress_line(app_name: &str, filename: &str) -> String {
  let progress_bar = create_progress_bar(1, 1, 10);
  let app_name = app_name.truecolor(255, 140, 0);
  format!("{SPACE}{app_name}: {filename} {progress_bar}  100%")
}

fn display_standard_progress(
  app_name: &str,
  filename: &str,
  bytes_done: u64,
  total_bytes: u64,
  bar_width: usize,
) {
  let progress_bar = create_progress_bar(bytes_done, total_bytes, bar_width);
  let percent = calculate_percent(bytes_done, total_bytes);
  let progress_line = format!("\r{app_name}: {filename} {progress_bar}  {percent}%");

  print!("{progress_line}");
  let _ = io::stdout().flush();
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_progress_bar_full() {
    assert_eq!(create_progress_bar(100, 100, 10), "▓▓▓▓▓▓▓▓▓▓");
  }

  #[test]
  fn test_percent_rounding() {
    assert_eq!(calculate_percent(1, 3), 33);
    assert_eq!(calculate_percent(3, 3), 100);
  }

  #[test]
  fn test_completed_progress_line() {
    use crate::APP_NAME;

    let app_name = APP_NAME.truecolor(255, 140, 0).to_string();

    assert_eq!(
      create_completed_progress_line(&app_name, "file.txt"),
      "  \u{1b}[38;2;255;140;0m\u{1b}[38;2;255;140;0msmog\u{1b}[39m\u{1b}[39m: file.txt ▓▓▓▓▓▓▓▓▓▓  100%"
    );
  }
}
