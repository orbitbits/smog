use crate::config::SPACE;
use crate::icons::{Icon, IconType};
use crate::sys_checks::is_superuser;
use crate::{eprintln_safe, println_safe};
use getrandom::fill as getrandom_fill;
use owo_colors::OwoColorize;
use std::fs::{self, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};

const BUFFER_SIZE: usize = 1024 * 1024;
const BLKGETSIZE64: libc::c_ulong = 0x8008_1272;
const BLKDISCARD: libc::c_ulong = 0x1277;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WipeMode {
  Overwrite,
  Discard,
}

impl WipeMode {
  pub fn label(self) -> &'static str {
    match self {
      Self::Overwrite => "overwrite",
      Self::Discard => "discard",
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
  Hdd,
  Ssd,
  Unknown,
}

impl DeviceType {
  fn label(self) -> &'static str {
    match self {
      Self::Hdd => "HDD",
      Self::Ssd => "SSD",
      Self::Unknown => "Unknown",
    }
  }
}

pub fn is_block_device(path: &Path) -> bool {
  fs::metadata(path)
    .map(|meta| meta.file_type().is_block_device())
    .unwrap_or(false)
}

pub fn detect_device_type(path: &Path) -> DeviceType {
  let Some(block_name) = block_name_for(path) else {
    return DeviceType::Unknown;
  };

  for rotational_path in rotational_candidates(&block_name) {
    let Ok(raw) = fs::read_to_string(rotational_path) else {
      continue;
    };

    return match raw.trim() {
      "0" => DeviceType::Ssd,
      "1" => DeviceType::Hdd,
      _ => DeviceType::Unknown,
    };
  }

  DeviceType::Unknown
}

pub fn auto_select_mode(device_type: DeviceType) -> WipeMode {
  match device_type {
    DeviceType::Ssd => WipeMode::Discard,
    DeviceType::Hdd | DeviceType::Unknown => WipeMode::Overwrite,
  }
}

pub fn wipe_block_device(
  device: &Path,
  requested_mode: Option<WipeMode>,
  iterations_raw: Option<&str>,
) -> io::Result<bool> {
  if !is_block_device(device) {
    return Err(io::Error::other("Path is not a block device."));
  }

  if !is_superuser() {
    return Err(io::Error::new(
      io::ErrorKind::PermissionDenied,
      "Disk wipe requires root privileges.",
    ));
  }

  if is_root_path(device)? {
    return Err(io::Error::other("Refusing to wipe '/'."));
  }

  if maps_to_root_device(device) {
    return Err(io::Error::other(
      "Refusing to wipe device that appears to back '/'.",
    ));
  }

  let device_type = detect_device_type(device);
  let mut selected_mode = requested_mode.unwrap_or_else(|| auto_select_mode(device_type));
  let explicit_mode = requested_mode.is_some();

  if selected_mode == WipeMode::Discard && !supports_discard(device) {
    if explicit_mode {
      return Err(io::Error::other(
        "Selected mode is discard, but this device does not advertise discard support.",
      ));
    }

    println_safe!(
      "{SPACE}{} {}",
      Icon::new(IconType::Warning),
      "Discard is not available on this device. Falling back to overwrite.".yellow()
    );
    selected_mode = WipeMode::Overwrite;
  }

  // TODO: Experimental
  println_safe!("[EXPERIMENTAL]");
  println_safe!(
    "{SPACE}Detected block device: {} ({})",
    device.display(),
    device_type.label()
  );
  println_safe!("{SPACE}Selected mode: {}", selected_mode.label());

  if selected_mode == WipeMode::Discard {
    println_safe!(
      "{SPACE}{} {}",
      Icon::new(IconType::Warning),
      "Warning: discard support may vary depending on device.".yellow()
    );
  }

  println_safe!("");
  println_safe!("{SPACE}This will PERMANENTLY ERASE all data on this device.");
  println_safe!("{SPACE}This action is irreversible.");
  println_safe!("");

  let Some(device_text) = device.to_str() else {
    return Err(io::Error::other("Device path is not valid UTF-8."));
  };
  let expected = format!("WIPE {device_text}");
  print!("{SPACE}Type \"{expected}\" to continue: ");
  let _ = io::stdout().flush();

  if !atty::is(atty::Stream::Stdin) {
    eprintln_safe!("Operation aborted: interactive confirmation requires a TTY.");
    return Ok(false);
  }

  let mut input = String::new();
  io::stdin().read_line(&mut input)?;
  if input.trim() != expected {
    println_safe!(
      "{SPACE}{} {}",
      Icon::new(IconType::Warning),
      "Operation canceled by confirmation mismatch.".yellow()
    );
    return Ok(false);
  }

  match selected_mode {
    WipeMode::Overwrite => wipe_overwrite(device, parse_iterations(iterations_raw)),
    WipeMode::Discard => wipe_discard(device),
  }?;

  println_safe!(
    "{SPACE}{} {}",
    Icon::new(IconType::Check),
    format!("Completed secure wipe on {}.", device.display()).green()
  );

  Ok(true)
}

fn wipe_overwrite(device: &Path, iterations: u32) -> io::Result<()> {
  let mut file = OpenOptions::new().write(true).open(device)?;
  let size = block_device_size(&file)?;
  let mut buffer = vec![0u8; BUFFER_SIZE];

  println_safe!(
    "{SPACE}{}",
    format!("Starting overwrite with {iterations} pass(es)...").cyan()
  );

  for pass in 1..=iterations {
    println_safe!("{SPACE}Pass {pass}/{iterations}...");
    file.seek(SeekFrom::Start(0))?;
    let mut written = 0u64;

    while written < size {
      let chunk = std::cmp::min((size - written) as usize, BUFFER_SIZE);
      getrandom_fill(&mut buffer[..chunk])
        .map_err(|err| io::Error::other(format!("Failed to generate random bytes: {err}")))?;
      file.write_all(&buffer[..chunk])?;
      written += chunk as u64;
    }

    file.sync_all()?;
  }

  Ok(())
}

fn wipe_discard(device: &Path) -> io::Result<()> {
  let file = OpenOptions::new().write(true).open(device)?;
  let size = block_device_size(&file)?;
  let range = [0u64, size];

  let rc = unsafe { libc::ioctl(file.as_raw_fd(), BLKDISCARD, &range) };
  if rc < 0 {
    return Err(io::Error::last_os_error());
  }

  file.sync_all()?;
  Ok(())
}

fn parse_iterations(iterations_raw: Option<&str>) -> u32 {
  iterations_raw
    .and_then(|value| value.parse::<u32>().ok())
    .filter(|value| *value > 0)
    .unwrap_or(1)
}

fn block_device_size(file: &std::fs::File) -> io::Result<u64> {
  let mut bytes = 0u64;
  let rc = unsafe { libc::ioctl(file.as_raw_fd(), BLKGETSIZE64, &mut bytes) };
  if rc < 0 {
    return Err(io::Error::last_os_error());
  }
  Ok(bytes)
}

fn supports_discard(device: &Path) -> bool {
  let Some(block_name) = block_name_for(device) else {
    return false;
  };

  let mut candidates = vec![
    Path::new("/sys/class/block")
      .join(&block_name)
      .join("queue/discard_max_bytes"),
  ];
  if let Some(top) = top_disk_name(&block_name)
    && top != block_name
  {
    candidates.push(
      Path::new("/sys/class/block")
        .join(top)
        .join("queue/discard_max_bytes"),
    );
  }

  for candidate in candidates {
    let Ok(raw) = fs::read_to_string(candidate) else {
      continue;
    };

    if raw
      .trim()
      .parse::<u64>()
      .ok()
      .is_some_and(|value| value > 0)
    {
      return true;
    }
  }

  false
}

fn maps_to_root_device(target: &Path) -> bool {
  let Some(root_source) = root_mount_source() else {
    return false;
  };

  let Some(target_name) = block_name_for(target) else {
    return false;
  };
  let Some(root_name) = block_name_for(&root_source) else {
    return false;
  };

  if target_name == root_name {
    return true;
  }

  let target_top = top_disk_name(&target_name).unwrap_or(target_name);
  let root_top = top_disk_name(&root_name).unwrap_or(root_name);
  target_top == root_top
}

fn is_root_path(path: &Path) -> io::Result<bool> {
  if path == Path::new("/") {
    return Ok(true);
  }

  match fs::canonicalize(path) {
    Ok(canonical) => Ok(canonical == Path::new("/")),
    Err(err) => {
      if err.kind() == io::ErrorKind::NotFound {
        Ok(false)
      } else {
        Err(err)
      }
    }
  }
}

fn root_mount_source() -> Option<PathBuf> {
  let mountinfo = fs::read_to_string("/proc/self/mountinfo").ok()?;

  for line in mountinfo.lines() {
    let mut split = line.split(" - ");
    let left = split.next()?;
    let right = split.next()?;

    let left_fields: Vec<_> = left.split_whitespace().collect();
    if left_fields.len() < 5 || left_fields[4] != "/" {
      continue;
    }

    let right_fields: Vec<_> = right.split_whitespace().collect();
    if right_fields.len() < 2 {
      continue;
    }

    let source = right_fields[1];
    if !source.starts_with("/dev/") {
      continue;
    }

    let source_path = PathBuf::from(source);
    return Some(fs::canonicalize(&source_path).unwrap_or(source_path));
  }

  None
}

fn block_name_for(path: &Path) -> Option<String> {
  let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
  canonical.file_name()?.to_str().map(ToOwned::to_owned)
}

fn rotational_candidates(block_name: &str) -> Vec<PathBuf> {
  let mut paths = vec![
    Path::new("/sys/class/block")
      .join(block_name)
      .join("queue/rotational"),
  ];
  if let Some(top) = top_disk_name(block_name)
    && top != block_name
  {
    paths.push(
      Path::new("/sys/class/block")
        .join(top)
        .join("queue/rotational"),
    );
  }
  paths
}

fn top_disk_name(block_name: &str) -> Option<String> {
  let sys_path = fs::canonicalize(Path::new("/sys/class/block").join(block_name)).ok()?;
  let components: Vec<_> = sys_path
    .components()
    .filter_map(|component| component.as_os_str().to_str())
    .collect();

  for pair in components.windows(2) {
    if pair[0] == "block" {
      return Some(pair[1].to_string());
    }
  }

  None
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_parse_iterations_default_for_devices() {
    assert_eq!(parse_iterations(None), 1);
    assert_eq!(parse_iterations(Some("0")), 1);
    assert_eq!(parse_iterations(Some("x")), 1);
    assert_eq!(parse_iterations(Some("3")), 3);
  }

  #[test]
  fn test_auto_mode_selection() {
    assert_eq!(auto_select_mode(DeviceType::Ssd), WipeMode::Discard);
    assert_eq!(auto_select_mode(DeviceType::Hdd), WipeMode::Overwrite);
    assert_eq!(auto_select_mode(DeviceType::Unknown), WipeMode::Overwrite);
  }
}
