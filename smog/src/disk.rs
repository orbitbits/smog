//! Block device wipe.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::Path;

use crate::config::SPACE;
use crate::icons::Icon;
use crate::mounts::{Mount, read_mounts, unescape};
use crate::output::{cyan, printable};
use crate::report::{Report, human_size, show};
use crate::shred::engine::{PassData, find_mismatch, overwrite_pass};
use crate::shred::patterns;
use crate::shred::progress::ProgressLine;
use crate::sys_checks::is_superuser;
use crate::sysfs::{DeviceType, Sysfs};
use crate::{print_safe, println_safe};

const BLKGETSIZE64: libc::c_ulong = 0x8008_1272;
const BLKDISCARD: libc::c_ulong = 0x1277;
const DEFAULT_PASSES: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WipeMode {
  Overwrite,
  Discard,
}

impl WipeMode {
  fn label(self) -> &'static str {
    match self {
      Self::Overwrite => "overwrite",
      Self::Discard => "discard",
    }
  }
}

pub struct WipeOptions {
  pub mode: Option<WipeMode>,
  pub passes: Option<u32>,
  pub verify: bool,
  pub dry_run: bool,
}

fn device_name(path: &Path) -> io::Result<String> {
  let real = fs::canonicalize(path)?;
  real
    .file_name()
    .and_then(|name| name.to_str())
    .map(ToOwned::to_owned)
    .ok_or_else(|| io::Error::other("cannot determine the device name"))
}

/// Passes and verification only exist when overwriting, so asking for them excludes discard.
fn select_mode(options: &WipeOptions, device_type: DeviceType, discard: bool) -> WipeMode {
  let overwrite_only = options.verify || options.passes.is_some();
  options.mode.unwrap_or(
    if device_type == DeviceType::Ssd && discard && !overwrite_only {
      WipeMode::Discard
    } else {
      WipeMode::Overwrite
    },
  )
}

/// Reason why the device is in use, considering its partitions and the layers above them.
fn usage(sysfs: &Sysfs, name: &str, mounts: &[Mount], swaps: &[String]) -> Option<String> {
  let affected = sysfs.dependents(name);
  let numbers: BTreeSet<String> = affected
    .iter()
    .filter_map(|name| sysfs.device_number(name))
    .collect();

  for mount in mounts {
    // Filesystems such as btrfs report an anonymous device number, so the source counts too.
    let source = device_name(&mount.source)
      .ok()
      .filter(|_| mount.source.starts_with("/dev"));
    if numbers.contains(&mount.device) || source.is_some_and(|name| affected.contains(&name)) {
      return Some(format!(
        "it is mounted on {}",
        printable(&mount.mount_point)
      ));
    }
  }
  if let Some(swap) = swaps.iter().find(|swap| affected.contains(*swap)) {
    return Some(format!("{swap} is active swap"));
  }

  // Other partitions of the system disk are refused as well.
  let root = mounts
    .iter()
    .rev()
    .find(|mount| mount.mount_point == Path::new("/"))?;
  let root_name = sysfs
    .name_of(&root.device)
    .or_else(|| device_name(&root.source).ok())?;
  let shares_disk = !sysfs
    .backing_disks(&root_name)
    .is_disjoint(&sysfs.backing_disks(name));
  shares_disk.then(|| "it is on the disk that holds '/'".to_string())
}

fn active_swaps() -> io::Result<Vec<String>> {
  let content = fs::read_to_string("/proc/swaps")?;
  let sources = content
    .lines()
    .skip(1)
    .filter_map(|line| line.split_whitespace().next());
  Ok(
    sources
      .filter_map(|source| device_name(&unescape(source)).ok())
      .collect(),
  )
}

/// Wipes one device after a typed confirmation. The outcome goes to the report; the return value
/// tells whether the next device may be processed.
pub fn wipe_block_device(device: &Path, options: &WipeOptions, report: &mut Report) -> bool {
  match wipe(device, options, report) {
    Ok(Some(bytes)) => report.process(device, bytes),
    Ok(None) => report.cancel("Operation canceled: confirmation not received."),
    Err(err) => report.fail(device, err),
  }
  report.success()
}

fn wipe(device: &Path, options: &WipeOptions, report: &mut Report) -> io::Result<Option<u64>> {
  let sysfs = Sysfs::default();
  let name = device_name(device)?;
  if let Some(reason) = usage(&sysfs, &name, &read_mounts()?, &active_swaps()?) {
    return Err(io::Error::other(format!("refusing to wipe: {reason}")));
  }

  let device_type = sysfs.device_type(&name);
  let discard = sysfs.supports_discard(&name);
  let mode = select_mode(options, device_type, discard);
  if mode == WipeMode::Discard && !discard {
    return Err(io::Error::other("this device does not support discard"));
  }
  let passes = options.passes.unwrap_or(DEFAULT_PASSES);

  println_safe!("[EXPERIMENTAL]");
  println_safe!(
    "{SPACE}Block device: {} ({})",
    printable(device),
    device_type.label()
  );
  println_safe!("{SPACE}Mode: {}", mode.label());
  if mode == WipeMode::Discard {
    report.warn(
      "Discard tells the drive that the data is unused; the drive decides if and when it is \
       erased. Use --mode overwrite to replace the content.",
    );
  } else if device_type == DeviceType::Ssd {
    report.warn("An SSD keeps spare blocks that overwriting cannot reach.");
  }
  if options.dry_run {
    let size = sysfs
      .size(&name)
      .ok_or_else(|| io::Error::other("cannot read the size"))?;
    return Ok(Some(size));
  }

  if !is_superuser() {
    let message = "wiping a device requires root privileges";
    return Err(io::Error::new(io::ErrorKind::PermissionDenied, message));
  }
  let file = open_exclusive(device, options.verify)?;
  let size = block_device_size(&file)?;

  println_safe!("{SPACE}Size: {}\n", human_size(size));
  println_safe!("{SPACE}This will PERMANENTLY ERASE all data on this device.\n");
  if !confirm(device)? {
    return Ok(None);
  }

  match mode {
    WipeMode::Overwrite => wipe_overwrite(&file, device, size, passes, options.verify)?,
    WipeMode::Discard => wipe_discard(&file, size)?,
  }
  show(
    Icon::Check,
    &format!("Completed wipe of {}.", printable(device)),
  );
  Ok(Some(size))
}

/// `O_EXCL` on a block device makes the kernel refuse one that is mounted or held by another
/// driver. The descriptor stays open, so the device cannot be mounted during the wipe.
fn open_exclusive(device: &Path, read: bool) -> io::Result<File> {
  let file = OpenOptions::new()
    .read(read)
    .write(true)
    .custom_flags(libc::O_EXCL)
    .open(device)
    .map_err(|err| match err.raw_os_error() {
      Some(libc::EBUSY) => io::Error::new(err.kind(), "the device is in use"),
      _ => err,
    })?;
  if !file.metadata()?.file_type().is_block_device() {
    return Err(io::Error::other("not a block device"));
  }
  Ok(file)
}

fn confirm(device: &Path) -> io::Result<bool> {
  if !io::stdin().is_terminal() {
    return Err(io::Error::other("the confirmation requires a terminal"));
  }
  let expected = format!("WIPE {}", printable(device));
  print_safe!("{SPACE}Type \"{expected}\" to continue: ");
  let mut input = String::new();
  io::stdin().read_line(&mut input)?;
  Ok(input.trim() == expected)
}

fn wipe_overwrite(
  file: &File,
  device: &Path,
  size: u64,
  passes: u32,
  verify: bool,
) -> io::Result<()> {
  let mut buffer = Vec::new();
  let mut last = None;
  for (index, pattern) in patterns::sequence(passes).enumerate() {
    let mut data = PassData::new(pattern)?;
    last = verify.then(|| data.replay());
    let label = format!("{} (pass {}/{passes})", printable(device), index + 1);
    let mut progress = ProgressLine::new(label, size);
    let result = overwrite_pass(file, size, &mut data, &mut buffer, &mut |bytes| {
      progress.advance(bytes)
    });
    match result {
      Ok(()) => progress.finish(),
      Err(err) => {
        progress.abandon();
        return Err(err);
      }
    }
  }

  if let Some(mut data) = last {
    println_safe!("{SPACE}{}", cyan("Verifying the last pass..."));
    if let Some(offset) = find_mismatch(file, size, &mut data, &mut buffer)? {
      return Err(io::Error::other(format!(
        "verification failed near byte {offset}"
      )));
    }
  }
  Ok(())
}

fn wipe_discard(file: &File, size: u64) -> io::Result<()> {
  let range = [0u64, size];
  // SAFETY: BLKDISCARD reads two u64 (offset, length) from the pointer, which `range` provides.
  let rc = unsafe { libc::ioctl(file.as_raw_fd(), BLKDISCARD, &range) };
  if rc < 0 {
    Err(io::Error::last_os_error())
  } else {
    file.sync_all()
  }
}

fn block_device_size(file: &File) -> io::Result<u64> {
  let mut bytes = 0u64;
  // SAFETY: BLKGETSIZE64 writes one u64 to the pointer, which `bytes` provides.
  let rc = unsafe { libc::ioctl(file.as_raw_fd(), BLKGETSIZE64, &mut bytes) };
  if rc < 0 {
    Err(io::Error::last_os_error())
  } else {
    Ok(bytes)
  }
}

/// Storage below a set of files, used to choose the number of threads and the warnings.
pub fn storage_of(dev: u64) -> DeviceType {
  let sysfs = Sysfs::default();
  let number = format!("{}:{}", libc::major(dev), libc::minor(dev));
  sysfs
    .name_of(&number)
    .map_or(DeviceType::Unknown, |name| sysfs.device_type(&name))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::sysfs::fake;

  fn mount(device: &str, mount_point: &str) -> Mount {
    Mount {
      device: device.into(),
      mount_point: mount_point.into(),
      fs_type: "ext4".into(),
      source: "none".into(),
    }
  }

  #[test]
  fn devices_in_use_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let sysfs = fake::sysfs(dir.path());
    let mounts = [mount("8:1", "/"), mount("254:0", "/home")];
    let reason = |name: &str, swaps: &[String]| usage(&sysfs, name, &mounts, swaps);

    assert!(reason("sda", &[]).unwrap().contains("mounted on /"));
    // /home is on LUKS over sdc1.
    for name in ["sdc", "sdc1", "dm-0"] {
      assert!(reason(name, &[]).unwrap().contains("/home"), "{name}");
    }
    assert_eq!(reason("sdc2", &[]), None);
    assert_eq!(reason("sdd", &[]), None);
    assert!(reason("sdd", &["sdd1".into()]).unwrap().contains("swap"));
  }

  #[test]
  fn disk_below_an_encrypted_root_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let sysfs = fake::sysfs(dir.path());
    let mounts = [mount("254:0", "/")];
    assert!(usage(&sysfs, "sdc", &mounts, &[]).is_some());
    assert!(
      usage(&sysfs, "sdc2", &mounts, &[])
        .unwrap()
        .contains("holds '/'")
    );
    assert_eq!(usage(&sysfs, "sda", &mounts, &[]), None);
  }

  #[test]
  fn mode_selection() {
    let options = |mode, passes, verify| WipeOptions {
      mode,
      passes,
      verify,
      dry_run: false,
    };
    let auto = options(None, None, false);
    assert_eq!(select_mode(&auto, DeviceType::Ssd, true), WipeMode::Discard);
    assert_eq!(
      select_mode(&auto, DeviceType::Ssd, false),
      WipeMode::Overwrite
    );
    assert_eq!(
      select_mode(&auto, DeviceType::Hdd, true),
      WipeMode::Overwrite
    );
    for explicit in [options(None, Some(2), false), options(None, None, true)] {
      assert_eq!(
        select_mode(&explicit, DeviceType::Ssd, true),
        WipeMode::Overwrite
      );
    }
  }
}
