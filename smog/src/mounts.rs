//! Mount table read from `/proc/self/mountinfo`.

use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
  /// `major:minor` of the filesystem.
  pub device: String,
  pub mount_point: PathBuf,
  pub fs_type: String,
  pub source: PathBuf,
}

pub fn read_mounts() -> io::Result<Vec<Mount>> {
  Ok(parse(&std::fs::read_to_string("/proc/self/mountinfo")?))
}

fn parse(content: &str) -> Vec<Mount> {
  content.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<Mount> {
  let (left, right) = line.split_once(" - ")?;
  let mut left = left.split(' ').skip(2);
  let device = left.next()?.to_string();
  let mount_point = unescape(left.nth(1)?);
  let mut right = right.split(' ');
  Some(Mount {
    device,
    mount_point,
    fs_type: right.next()?.to_string(),
    source: unescape(right.next()?),
  })
}

/// The kernel writes space, tab, line feed and backslash as three octal digits.
pub fn unescape(field: &str) -> PathBuf {
  let bytes = field.as_bytes();
  let mut out = Vec::with_capacity(bytes.len());
  let mut i = 0;
  while i < bytes.len() {
    let code = (bytes[i] == b'\\')
      .then(|| field.get(i + 1..i + 4))
      .flatten()
      .and_then(|digits| u8::from_str_radix(digits, 8).ok());
    if let Some(byte) = code {
      out.push(byte);
      i += 4;
    } else {
      out.push(bytes[i]);
      i += 1;
    }
  }
  PathBuf::from(OsString::from_vec(out))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_optional_fields_and_escapes() {
    let mounts = parse(
      "36 35 254:0 / /home rw,noatime shared:1 master:2 - ext4 /dev/mapper/home rw\n\
       37 35 8:49 /sub /mnt/my\\040disk rw - exfat /dev/sdd1 rw\nbroken line\n",
    );
    assert_eq!(mounts.len(), 2);
    assert_eq!(mounts[0].device, "254:0");
    assert_eq!(mounts[0].source, PathBuf::from("/dev/mapper/home"));
    assert_eq!(mounts[1].mount_point, PathBuf::from("/mnt/my disk"));
    assert_eq!(mounts[1].fs_type, "exfat");
  }
}
