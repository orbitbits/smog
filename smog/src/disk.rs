//! Block device wipe.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileExt, FileTypeExt, MetadataExt, OpenOptionsExt};
use std::path::Path;

use crate::config::SPACE;
use crate::gui::{Handle, Prompt};
use crate::icons::Icon;
use crate::mounts::{Mount, read_mounts, unescape};
use crate::output::printable;
use crate::report::{Report, human_size, show};
use crate::shred::engine::{PassData, find_mismatch, overwrite_pass};
use crate::shred::patterns;
use crate::shred::progress::Progress;
use crate::sys_checks::is_superuser;
use crate::sysfs::{DeviceType, Sysfs};
use crate::{print_safe, println_safe};

const BLKGETSIZE64: libc::c_ulong = 0x8008_1272;
const BLKDISCARD: libc::c_ulong = 0x1277;
const BLKRRPART: libc::c_ulong = 0x125F;
const DEFAULT_PASSES: u32 = 1;

/// Discard is sent in pieces, so there is progress and a chance to stop.
const DISCARD_CHUNK: u64 = 1024 * 1024 * 1024;

/// Samples compared before and after a discard to detect a device that ignores it.
const SAMPLES: u64 = 256;
const SAMPLE_SIZE: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WipeMode {
  Overwrite,
  Discard,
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

/// Reason why the device cannot be written.
fn unusable(sysfs: &Sysfs, name: &str) -> Option<&'static str> {
  if sysfs.is_read_only(name) {
    return Some("the device is read-only");
  }
  (sysfs.size(name) == Some(0)).then_some("the device is empty: no medium or no capacity")
}

/// Wipes one device after a typed confirmation. The outcome goes to the report; the return value
/// tells whether the next device may be processed.
pub fn wipe_block_device(
  device: &Path,
  options: &WipeOptions,
  window: Option<&Handle>,
  report: &mut Report,
) -> bool {
  match wipe(device, options, window, report) {
    Ok(Some(bytes)) => report.process(device, bytes),
    Ok(None) => report.cancel("Operation canceled: confirmation not received."),
    Err(err) => report.fail_io(device, &err),
  }
  report.success()
}

fn wipe(
  device: &Path,
  options: &WipeOptions,
  window: Option<&Handle>,
  report: &mut Report,
) -> io::Result<Option<u64>> {
  let sysfs = Sysfs::default();
  let name = device_name(device)?;
  if let Some(reason) = usage(&sysfs, &name, &read_mounts()?, &active_swaps()?) {
    return Err(io::Error::other(format!("refusing to wipe: {reason}")));
  }
  if let Some(reason) = unusable(&sysfs, &name) {
    return Err(io::Error::other(reason));
  }

  let device_type = sysfs.device_type(&name);
  let discard = sysfs.supports_discard(&name);
  let mode = select_mode(options, device_type, discard);
  if mode == WipeMode::Discard && !discard {
    return Err(io::Error::other(
      "this device does not support discard; use --mode overwrite",
    ));
  }
  let passes = options.passes.unwrap_or(DEFAULT_PASSES);
  let size = sysfs
    .size(&name)
    .ok_or_else(|| io::Error::other("cannot read the size"))?;

  let details = describe(&sysfs, device, &name, device_type, mode, passes, size);
  for line in &details {
    println_safe!("{SPACE}{line}");
  }
  let known_warnings = report.warnings.len();
  if mode == WipeMode::Discard {
    report.warn("Warning: discard support may vary depending on device.");
    report.warn(
      "Discard tells the drive that the data is unused; the drive decides if and when it is \
       erased. Use --mode overwrite to replace the content.",
    );
  } else if device_type == DeviceType::Ssd {
    report.warn("An SSD keeps spare blocks that overwriting cannot reach.");
  }
  if options.dry_run {
    return Ok(Some(size));
  }

  if !is_superuser() {
    let message = "wiping a device requires root privileges";
    return Err(io::Error::new(io::ErrorKind::PermissionDenied, message));
  }
  let file = open_exclusive(device)?;
  // The path may have been replaced, or the medium changed, after the checks above.
  let opened = file.metadata()?.rdev();
  let opened = format!("{}:{}", libc::major(opened), libc::minor(opened));
  if sysfs.device_number(&name) != Some(opened) || block_device_size(&file)? != size {
    return Err(io::Error::other("the device changed during the checks"));
  }

  let accepted = match window {
    Some(window) => window.confirm(Prompt {
      title: "Wipe a block device".to_string(),
      details: details
        .into_iter()
        .chain(IRREVERSIBLE.map(ToString::to_string))
        .collect(),
      warnings: report.warnings[known_warnings..].to_vec(),
      phrase: Some(phrase(device)),
      accept: "Wipe",
    }),
    None => confirm(device)?,
  };
  if !accepted {
    return Ok(None);
  }

  match mode {
    WipeMode::Overwrite => wipe_overwrite(&file, device, size, passes, options.verify, window)?,
    WipeMode::Discard => {
      let ranges = discard_ranges(sysfs.start(&name), size);
      if let Some(warning) = wipe_discard(&file, device, size, ranges, window)? {
        report.warn(warning);
      }
    }
  }
  if sysfs.whole_disk(&name) == name {
    // SAFETY: BLKRRPART takes no argument. It only makes the kernel forget the old partitions;
    // devices without partition support reject it, which changes nothing.
    unsafe { libc::ioctl(file.as_raw_fd(), BLKRRPART) };
  }
  show(
    Icon::Check,
    &format!("Completed wipe of {}.", printable(device)),
  );
  Ok(Some(size))
}

/// Description that lets the user recognize the device before confirming.
fn describe(
  sysfs: &Sysfs,
  device: &Path,
  name: &str,
  device_type: DeviceType,
  mode: WipeMode,
  passes: u32,
  size: u64,
) -> Vec<String> {
  let mut lines = vec![format!(
    "Detected block device: {} ({})",
    printable(device),
    device_type.label()
  )];
  if let Some(model) = sysfs.model(name) {
    lines.push(format!("Model: {}", printable(Path::new(&model))));
  }
  lines.push(format!("Size: {}", human_size(size)));
  let partitions = sysfs.partitions(name);
  if !partitions.is_empty() {
    let partitions: Vec<_> = partitions.into_iter().collect();
    lines.push(format!("Partitions: {}", partitions.join(", ")));
  }
  lines.push(match mode {
    WipeMode::Overwrite => format!("Selected mode: overwrite ({passes} pass(es))"),
    WipeMode::Discard => "Selected mode: discard".to_string(),
  });
  lines
}

/// `O_EXCL` on a block device makes the kernel refuse one that is mounted or held by another
/// driver. The descriptor stays open, so the device cannot be mounted during the wipe.
fn open_exclusive(device: &Path) -> io::Result<File> {
  let file = OpenOptions::new()
    .read(true)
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

const IRREVERSIBLE: [&str; 2] = [
  "This will PERMANENTLY ERASE all data on this device.",
  "This action is irreversible.",
];

fn phrase(device: &Path) -> String {
  format!("WIPE {}", printable(device))
}

fn confirm(device: &Path) -> io::Result<bool> {
  if !io::stdin().is_terminal() {
    return Err(io::Error::other("the confirmation requires a terminal"));
  }
  println_safe!("");
  for line in IRREVERSIBLE {
    println_safe!("{SPACE}{line}");
  }
  let expected = phrase(device);
  print_safe!("\n{SPACE}Type \"{expected}\" to continue: ");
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
  window: Option<&Handle>,
) -> io::Result<()> {
  let mut buffer = Vec::new();
  let mut last = None;
  for (index, pattern) in patterns::sequence(passes).enumerate() {
    let mut data = PassData::new(pattern)?;
    last = verify.then(|| data.replay());
    let label = format!("{} (pass {}/{passes})", printable(device), index + 1);
    let mut progress = Progress::new(window, label, size);
    let result = overwrite_pass(file, size, &mut data, &mut buffer, &mut |bytes| {
      progress.advance(bytes)
    });
    progress.end(&result);
    result?;
  }

  if let Some(mut data) = last {
    let label = format!("{} (verifying)", printable(device));
    let mut progress = Progress::new(window, label, size);
    let result = find_mismatch(file, size, &mut data, &mut buffer, &mut |bytes| {
      progress.advance(bytes)
    })
    .and_then(|mismatch| match mismatch {
      Some(offset) => Err(io::Error::other(format!(
        "verification failed near byte {offset}"
      ))),
      None => Ok(()),
    });
    progress.end(&result);
    result?;
  }
  Ok(())
}

/// Splits a device that starts at `start` of its disk into (offset, length) pieces.
///
/// The drive ignores blocks covered only in part, so the cuts are aligned to the disk and not
/// to the partition.
fn discard_ranges(start: u64, size: u64) -> impl Iterator<Item = (u64, u64)> {
  let mut offset = 0;
  std::iter::from_fn(move || {
    let to_boundary = DISCARD_CHUNK - (start + offset) % DISCARD_CHUNK;
    let len = to_boundary.min(size - offset);
    let range = (offset, len);
    offset += len;
    (len > 0).then_some(range)
  })
}

/// Discards the ranges and checks samples. Returns a warning when part of the data remains.
fn wipe_discard(
  file: &File,
  device: &Path,
  size: u64,
  ranges: impl Iterator<Item = (u64, u64)>,
  window: Option<&Handle>,
) -> io::Result<Option<&'static str>> {
  let before = read_samples(file, size)?;
  let mut progress = Progress::new(window, format!("{} (discard)", printable(device)), size);
  let result = discard(file, ranges, &mut |bytes| progress.advance(bytes));
  progress.end(&result);
  result?;

  match compare_samples(&before, &read_samples(file, size)?) {
    Retained::Nothing => Ok(None),
    Retained::Part => Ok(Some(
      "Part of the old data can still be read after the discard. Use --mode overwrite to \
       replace it.",
    )),
    Retained::Everything => Err(io::Error::other(
      "the device ignored the discard and the old data can still be read; use --mode overwrite",
    )),
  }
}

fn discard(
  file: &File,
  ranges: impl Iterator<Item = (u64, u64)>,
  on_chunk: &mut dyn FnMut(u64) -> io::Result<()>,
) -> io::Result<()> {
  for (offset, len) in ranges {
    let range = [offset, len];
    // SAFETY: BLKDISCARD reads two u64 (offset, length) from the pointer, which `range` provides.
    if unsafe { libc::ioctl(file.as_raw_fd(), BLKDISCARD, &range) } < 0 {
      return Err(io::Error::last_os_error());
    }
    on_chunk(len)?;
  }
  file.sync_all()
}

#[derive(Debug, PartialEq, Eq)]
enum Retained {
  Nothing,
  Part,
  Everything,
}

/// Reads blocks spread over the device. The kernel drops the cached pages of a discarded range,
/// so the reads after a discard come from the device.
fn read_samples(file: &File, size: u64) -> io::Result<Vec<Vec<u8>>> {
  let block = SAMPLE_SIZE as u64;
  let step = (size / SAMPLES).next_multiple_of(block).max(block);
  (0..size / block * block)
    .step_by(step as usize)
    .map(|offset| {
      let mut sample = vec![0u8; SAMPLE_SIZE];
      file.read_exact_at(&mut sample, offset).map(|()| sample)
    })
    .collect()
}

/// Blocks filled with one byte look the same as erased ones and say nothing.
fn compare_samples(before: &[Vec<u8>], after: &[Vec<u8>]) -> Retained {
  let has_data = |sample: &[u8]| sample.windows(2).any(|pair| pair[0] != pair[1]);
  let (kept, erased): (Vec<_>, Vec<_>) = before
    .iter()
    .zip(after)
    .filter(|(before, _)| has_data(before))
    .partition(|(before, after)| before == after);
  match (kept.is_empty(), erased.is_empty()) {
    (true, _) => Retained::Nothing,
    (false, true) => Retained::Everything,
    (false, false) => Retained::Part,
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
  fn read_only_and_empty_devices_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let sysfs = fake::sysfs(dir.path());
    let disk = dir.path().join("class/block/sdd");
    fs::write(disk.join("size"), "2048\n").unwrap();
    assert_eq!(unusable(&sysfs, "sdd"), None);
    fs::write(disk.join("size"), "0\n").unwrap();
    assert!(unusable(&sysfs, "sdd").unwrap().contains("empty"));
    fs::write(disk.join("ro"), "1\n").unwrap();
    assert!(unusable(&sysfs, "sdd").unwrap().contains("read-only"));
  }

  #[test]
  fn discard_covers_the_device_with_cuts_aligned_to_the_disk() {
    const MIB: u64 = 1024 * 1024;
    let ranges = |start, size| discard_ranges(start, size).collect::<Vec<_>>();
    assert_eq!(ranges(0, 512), [(0, 512)]);
    assert_eq!(ranges(0, DISCARD_CHUNK), [(0, DISCARD_CHUNK)]);
    let first = DISCARD_CHUNK - MIB;
    assert_eq!(
      ranges(MIB, DISCARD_CHUNK * 2),
      [
        (0, first),
        (first, DISCARD_CHUNK),
        (first + DISCARD_CHUNK, MIB)
      ]
    );
  }

  #[test]
  fn samples_reveal_a_discard_that_was_ignored() {
    let data = |seed: u8| (0..=255).map(|n: u8| n ^ seed).collect::<Vec<u8>>();
    let blank = |byte| vec![byte; 256];
    let before = [data(1), blank(0), data(2)];
    assert_eq!(compare_samples(&before, &before), Retained::Everything);
    assert_eq!(
      compare_samples(&before, &[blank(0), blank(0), data(2)]),
      Retained::Part
    );
    for erased in [0, 0xff] {
      let after = [blank(erased), blank(erased), blank(erased)];
      assert_eq!(compare_samples(&before, &after), Retained::Nothing);
    }
    assert_eq!(compare_samples(&[blank(0)], &[blank(0)]), Retained::Nothing);
  }

  #[test]
  fn samples_stay_inside_the_device() {
    let file = tempfile::tempfile().unwrap();
    for (size, count) in [(512, 0), (4096, 1), (10_000, 2), (64 << 20, 256)] {
      file.set_len(size).unwrap();
      assert_eq!(read_samples(&file, size).unwrap().len(), count, "{size}");
    }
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
