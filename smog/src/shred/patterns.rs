//! Overwrite patterns and the sequence used for a number of passes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverwritePattern {
  /// Cryptographically secure random data.
  Random,
  /// Every byte with the same value.
  Byte(u8),
}

/// Returns exactly `passes` patterns: 0x55, 0xAA and random in a cycle, always ending in
/// random so the final content does not reveal a fixed pattern.
pub fn sequence(passes: u32) -> impl Iterator<Item = OverwritePattern> {
  const CYCLE: [OverwritePattern; 3] = [
    OverwritePattern::Byte(0x55),
    OverwritePattern::Byte(0xAA),
    OverwritePattern::Random,
  ];

  (1..=passes).map(move |pass| {
    if pass == passes {
      OverwritePattern::Random
    } else {
      CYCLE[(pass as usize - 1) % CYCLE.len()]
    }
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use OverwritePattern::{Byte, Random};

  #[test]
  fn sequence_has_the_exact_number_of_passes_and_ends_in_random() {
    for passes in 1..=100 {
      let patterns: Vec<_> = sequence(passes).collect();
      assert_eq!(patterns.len(), passes as usize);
      assert_eq!(patterns.last(), Some(&Random));
    }
    assert_eq!(
      sequence(3).collect::<Vec<_>>(),
      [Byte(0x55), Byte(0xAA), Random]
    );
  }
}
