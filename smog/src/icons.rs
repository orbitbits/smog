use std::fmt;

use crate::output::{green, red, yellow};

#[derive(Debug, Clone, Copy)]
pub enum Icon {
  Check,
  Error,
  Warning,
}

/// POSIX precedence: the first variable that is set and not empty decides the locale.
fn locale_is_utf8() -> bool {
  ["LC_ALL", "LC_CTYPE", "LANG"]
    .iter()
    .filter_map(|name| std::env::var(name).ok())
    .find(|value| !value.is_empty())
    .is_some_and(|value| {
      let value = value.to_ascii_lowercase();
      value.contains("utf-8") || value.contains("utf8")
    })
}

impl fmt::Display for Icon {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let unicode = locale_is_utf8();
    let symbol = match self {
      Self::Check => green(if unicode { "✓" } else { "[ok]" }),
      Self::Error => red(if unicode { "✖" } else { "[error]" }),
      Self::Warning => yellow(if unicode { "⚠" } else { "[warning]" }),
    };
    f.write_str(&symbol)
  }
}
