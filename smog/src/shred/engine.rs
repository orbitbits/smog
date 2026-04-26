//! Secure file overwrite engine.
//!
//! Implements:
//! - Multiple passes with Gutmann patterns
//! - fsync() after each pass
//! - File truncation before deletion
//! - Secure progressive renaming

use getrandom::fill as getrandom_fill;
use std::fs::File;
use std::io;
use std::os::unix::fs::FileExt;
use std::path::Path;

use super::patterns::OverwritePattern;

/// I/O buffer size (1 MB)
const BLOCK_SIZE: usize = 1024 * 1024;

/// Overwrites a file with a specific pattern using positional writes.
pub fn overwrite_pass(
  file: &File,
  size: u64,
  pattern: OverwritePattern,
  mut on_chunk_written: impl FnMut(u64),
) -> io::Result<()> {
  let mut buffer = vec![0u8; BLOCK_SIZE];
  let mut offset = 0u64;

  while offset < size {
    let chunk = std::cmp::min((size - offset) as usize, BLOCK_SIZE);
    let slice = &mut buffer[..chunk];

    match pattern.byte_value() {
      Some(byte) => slice.fill(byte),
      None => {
        getrandom_fill(slice)
          .map_err(|err| io::Error::other(format!("Failed to generate random bytes: {err}")))?;
      }
    }

    file.write_all_at(slice, offset)?;
    offset += chunk as u64;
    on_chunk_written(chunk as u64);
  }

  file.sync_all()?;
  Ok(())
}

/// Truncates a file to zero size.
pub fn truncate_file(file: &File) -> io::Result<()> {
  file.set_len(0)?;
  file.sync_all()?;
  Ok(())
}

/// Progressively renames file with random names, then securely removes it.
pub fn secure_remove(path: &Path) -> io::Result<()> {
  if !path.exists() {
    return Ok(());
  }

  let parent = path.parent().unwrap_or(Path::new("."));
  let original_name_len = path
    .file_name()
    .and_then(|n| n.to_str())
    .map(|s| s.len())
    .unwrap_or(1);

  let mut current = path.to_path_buf();

  for len in (1..=original_name_len).rev() {
    let new_name = generate_random_name(len);
    let new_path = parent.join(&new_name);

    if std::fs::rename(&current, &new_path).is_err() {
      return std::fs::remove_file(&current);
    }

    #[cfg(unix)]
    {
      let _ = File::open(parent).and_then(|f| f.sync_all());
    }

    current = new_path;
  }

  std::fs::remove_file(&current)?;

  #[cfg(unix)]
  {
    let _ = File::open(parent).and_then(|f| f.sync_all());
  }

  Ok(())
}

fn generate_random_name(len: usize) -> String {
  const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
  let mut name = String::with_capacity(len);
  let mut byte = [0u8; 1];

  for _ in 0..len {
    let _ = getrandom_fill(&mut byte);
    name.push(CHARS[byte[0] as usize % CHARS.len()] as char);
  }

  name
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::{Read, Seek, SeekFrom, Write};

  #[test]
  fn test_generate_random_name_length() {
    for len in [1, 5, 10, 20] {
      let name = generate_random_name(len);
      assert_eq!(name.len(), len);
      assert!(name.chars().all(|c| c.is_ascii_alphanumeric()));
    }
  }

  #[test]
  fn test_overwrite_pass_fixed_pattern() {
    let mut temp = tempfile::NamedTempFile::new().unwrap();
    temp.write_all(&[0u8; 32]).unwrap();

    let file = temp.reopen().unwrap();
    overwrite_pass(&file, 32, OverwritePattern::Pattern55, |_| {}).unwrap();

    let mut verify = temp.reopen().unwrap();
    verify.seek(SeekFrom::Start(0)).unwrap();
    let mut buf = [0u8; 32];
    verify.read_exact(&mut buf).unwrap();
    assert!(buf.iter().all(|byte| *byte == 0x55));
  }
}
