use owo_colors::OwoColorize;
use std::fmt;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum IconType {
  Check,
  Error,
  Warning,
  Info,
}

pub struct Icon {
  kind: IconType,
  use_unicode: bool,
}

impl Icon {
  pub fn new(kind: IconType) -> Self {
    // Checks if the LANG environment variable contains UTF-8
    // or if we are not in a "dumb" terminal
    let unicode_available = std::env::var("LANG")
      .map(|l| l.contains("UTF-8"))
      .unwrap_or(false);

    Self {
      kind,
      use_unicode: unicode_available,
    }
  }

  /// Forces the use of the text format [ok], [error], etc.
  #[allow(dead_code)]
  pub fn fallback(mut self) -> Self {
    self.use_unicode = false;
    self
  }
}

impl fmt::Display for Icon {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let symbol = match (self.kind, self.use_unicode) {
      (IconType::Check, true) => "✓".green().to_string(),
      (IconType::Check, false) => "[ok]".green().to_string(),

      (IconType::Error, true) => "✖".red().to_string(),
      (IconType::Error, false) => "[error]".red().to_string(),

      (IconType::Warning, true) => "⚠".yellow().to_string(),
      (IconType::Warning, false) => "[warning]".yellow().to_string(),

      (IconType::Info, true) => "ℹ".cyan().to_string(),
      (IconType::Info, false) => "[info]".cyan().to_string(),
    };
    write!(f, "{}", symbol)
  }
}
