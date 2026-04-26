//! Secure overwrite patterns (Gutmann + modern)
//!
//! The 4 patterns used:
//! 1. Random (OsRng)
//! 2. 0x55 (01010101)
//! 3. 0xAA (10101010)
//! 4. Zeros (00000000)

/// Overwrite patterns used (simplified Gutmann)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverwritePattern {
  /// Cryptographically secure random data (OsRng)
  Random,
  /// Bit pattern 0101... (0x55)
  Pattern55,
  /// Bit pattern 1010... (0xAA) - complement of previous
  PatternAA,
  /// Zeros (0x00) - final pass to hide destruction
  Zeros,
}

impl OverwritePattern {
  /// Returns visual representation of the pattern
  pub fn description(&self) -> &'static str {
    match self {
      Self::Random => "random",
      Self::Pattern55 => "0x55",
      Self::PatternAA => "0xAA",
      Self::Zeros => "zeros",
    }
  }

  /// Returns the fixed byte value for the pattern (None for random)
  pub fn byte_value(&self) -> Option<u8> {
    match self {
      Self::Random => None,
      Self::Pattern55 => Some(0x55),
      Self::PatternAA => Some(0xAA),
      Self::Zeros => Some(0x00),
    }
  }
}

/// Standard overwrite sequence (simplified Gutmann with 4 passes)
/// GNU shred uses this pattern
pub const GUTMANN_PATTERNS: &[OverwritePattern] = &[
  OverwritePattern::Random,    // Pass 1: random
  OverwritePattern::Pattern55, // Pass 2: 0x55
  OverwritePattern::PatternAA, // Pass 3: 0xAA
  OverwritePattern::Zeros,     // Pass 4: zeros (final)
];

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_pattern_descriptions() {
    assert_eq!(OverwritePattern::Random.description(), "random");
    assert_eq!(OverwritePattern::Pattern55.description(), "0x55");
    assert_eq!(OverwritePattern::PatternAA.description(), "0xAA");
    assert_eq!(OverwritePattern::Zeros.description(), "zeros");
  }

  #[test]
  fn test_byte_values() {
    assert_eq!(OverwritePattern::Random.byte_value(), None);
    assert_eq!(OverwritePattern::Pattern55.byte_value(), Some(0x55));
    assert_eq!(OverwritePattern::PatternAA.byte_value(), Some(0xAA));
    assert_eq!(OverwritePattern::Zeros.byte_value(), Some(0x00));
  }
}
