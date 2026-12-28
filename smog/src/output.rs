//! Terminal output that never aborts a destructive operation.
//!
//! `println!` panics when the reader goes away (`smog dir | head`), which would stop in the
//! middle of a wipe. These helpers ignore write errors instead.

use std::fmt::{Arguments, Display};
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use owo_colors::{AnsiColors, OwoColorize};

/// With `--json`, stdout carries only the report and messages go to stderr.
static MESSAGES_TO_STDERR: AtomicBool = AtomicBool::new(false);

pub fn send_messages_to_stderr() {
  MESSAGES_TO_STDERR.store(true, Ordering::Relaxed);
}

fn messages_to_stderr() -> bool {
  MESSAGES_TO_STDERR.load(Ordering::Relaxed)
}

/// Writes a message without a line break and flushes it.
pub fn print_safe(args: Arguments) {
  if messages_to_stderr() {
    let _ = io::stderr().lock().write_fmt(args);
  } else {
    let mut out = io::stdout().lock();
    let _ = out.write_fmt(args);
    let _ = out.flush();
  }
}

pub fn println_safe(args: Arguments) {
  print_safe(format_args!("{args}\n"));
}

pub fn eprintln_safe(args: Arguments) {
  let _ = writeln!(io::stderr().lock(), "{args}");
}

pub fn messages_are_on_terminal() -> bool {
  if messages_to_stderr() {
    io::stderr().is_terminal()
  } else {
    io::stdout().is_terminal()
  }
}

fn colors_enabled() -> bool {
  static ENABLED: OnceLock<bool> = OnceLock::new();
  *ENABLED.get_or_init(|| {
    std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty()) && messages_are_on_terminal()
  })
}

fn paint(text: impl Display, color: AnsiColors) -> String {
  if colors_enabled() {
    text.color(color).to_string()
  } else {
    text.to_string()
  }
}

pub fn green(text: impl Display) -> String {
  paint(text, AnsiColors::Green)
}

pub fn yellow(text: impl Display) -> String {
  paint(text, AnsiColors::Yellow)
}

pub fn red(text: impl Display) -> String {
  paint(text, AnsiColors::Red)
}

pub fn cyan(text: impl Display) -> String {
  paint(text, AnsiColors::Cyan)
}

pub fn orange(text: impl Display) -> String {
  if colors_enabled() {
    text.truecolor(255, 140, 0).to_string()
  } else {
    text.to_string()
  }
}

/// Path ready for display: control characters are escaped, because a file name may carry
/// terminal escape sequences.
pub fn printable(path: &Path) -> String {
  let mut text = String::new();
  for c in path.to_string_lossy().chars() {
    if c.is_control() {
      text.extend(c.escape_default())
    } else {
      text.push(c)
    }
  }
  text
}

pub fn printable_name(path: &Path) -> String {
  path
    .file_name()
    .map_or_else(|| printable(path), |name| printable(Path::new(name)))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn printable_escapes_terminal_sequences() {
    assert_eq!(printable(Path::new("a\x1b[31mb\n")), "a\\u{1b}[31mb\\n");
    assert_eq!(printable(Path::new("ação.txt")), "ação.txt");
  }
}
