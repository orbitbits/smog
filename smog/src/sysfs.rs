//! Block device topology from sysfs.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
  Hdd,
  Ssd,
  Unknown,
}

impl DeviceType {
  pub fn label(self) -> &'static str {
    match self {
      Self::Hdd => "HDD",
      Self::Ssd => "SSD",
      Self::Unknown => "Unknown",
    }
  }
}

pub struct Sysfs {
  root: PathBuf,
}

impl Default for Sysfs {
  fn default() -> Self {
    Self::at("/sys")
  }
}

impl Sysfs {
  pub fn at(root: impl Into<PathBuf>) -> Self {
    Self { root: root.into() }
  }

  /// Real directory of a block device; for a partition it is inside the directory of its disk.
  fn dir(&self, name: &str) -> Option<PathBuf> {
    fs::canonicalize(self.root.join("class/block").join(name)).ok()
  }

  fn entries(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
      return Vec::new();
    };
    entries
      .flatten()
      .filter_map(|entry| entry.file_name().into_string().ok())
      .collect()
  }

  /// Kernel name of a `major:minor` pair.
  pub fn name_of(&self, device: &str) -> Option<String> {
    let dir = fs::canonicalize(self.root.join("dev/block").join(device)).ok()?;
    dir.file_name()?.to_str().map(ToOwned::to_owned)
  }

  pub fn device_number(&self, name: &str) -> Option<String> {
    let raw = fs::read_to_string(self.dir(name)?.join("dev")).ok()?;
    Some(raw.trim().to_string())
  }

  /// Name of the disk that contains a partition, or the name itself.
  pub fn whole_disk(&self, name: &str) -> String {
    self
      .dir(name)
      .filter(|dir| dir.join("partition").exists())
      .and_then(|dir| Some(dir.parent()?.file_name()?.to_str()?.to_string()))
      .unwrap_or_else(|| name.to_string())
  }

  /// The device, its partitions and everything built on them (LUKS, LVM, RAID).
  pub fn dependents(&self, name: &str) -> BTreeSet<String> {
    self.closure(name, |dir| {
      let partitions = Self::entries(dir)
        .into_iter()
        .filter(|entry| dir.join(entry).join("partition").exists());
      partitions
        .chain(Self::entries(&dir.join("holders")))
        .collect()
    })
  }

  /// Physical disks below a device, through any number of layers.
  pub fn backing_disks(&self, name: &str) -> BTreeSet<String> {
    let layers = self.closure(name, |dir| Self::entries(&dir.join("slaves")));
    layers.iter().map(|layer| self.whole_disk(layer)).collect()
  }

  fn closure(&self, name: &str, next: impl Fn(&Path) -> Vec<String>) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![name.to_string()];
    while let Some(name) = pending.pop() {
      if let Some(dir) = self.dir(&name) {
        pending.extend(next(&dir).into_iter().filter(|other| !seen.contains(other)));
      }
      seen.insert(name);
    }
    seen
  }

  /// Reads a queue attribute, which exists on the disk but not on its partitions.
  fn queue_value(&self, name: &str, attribute: &str) -> Option<u64> {
    let dir = self.dir(&self.whole_disk(name))?;
    fs::read_to_string(dir.join("queue").join(attribute))
      .ok()?
      .trim()
      .parse()
      .ok()
  }

  pub fn device_type(&self, name: &str) -> DeviceType {
    match self.queue_value(name, "rotational") {
      Some(0) => DeviceType::Ssd,
      Some(1) => DeviceType::Hdd,
      _ => DeviceType::Unknown,
    }
  }

  pub fn supports_discard(&self, name: &str) -> bool {
    self
      .queue_value(name, "discard_max_bytes")
      .is_some_and(|bytes| bytes > 0)
  }

  /// Size in bytes; sysfs always counts sectors of 512 bytes.
  pub fn size(&self, name: &str) -> Option<u64> {
    let raw = fs::read_to_string(self.dir(name)?.join("size")).ok()?;
    raw.trim().parse::<u64>().ok()?.checked_mul(512)
  }
}

#[cfg(test)]
pub mod fake {
  use super::*;
  use std::os::unix::fs::symlink;

  fn add(root: &Path, name: &str, dir: &str, device: &str) {
    let path = root.join(dir);
    fs::create_dir_all(path.join("holders")).unwrap();
    fs::create_dir_all(path.join("slaves")).unwrap();
    fs::write(path.join("dev"), format!("{device}\n")).unwrap();
    symlink(&path, root.join("class/block").join(name)).unwrap();
    symlink(&path, root.join("dev/block").join(device)).unwrap();
  }

  /// sda (SSD): sda1. sdc (HDD): sdc1 -> dm-0 (LUKS), sdc2. sdd (HDD): sdd1.
  pub fn sysfs(root: &Path) -> Sysfs {
    fs::create_dir_all(root.join("class/block")).unwrap();
    fs::create_dir_all(root.join("dev/block")).unwrap();
    for (disk, minor, rotational) in [("sda", 0, 0), ("sdc", 32, 1), ("sdd", 48, 1)] {
      let dir = format!("devices/block/{disk}");
      add(root, disk, &dir, &format!("8:{minor}"));
      fs::create_dir_all(root.join(&dir).join("queue")).unwrap();
      fs::write(
        root.join(&dir).join("queue/rotational"),
        format!("{rotational}\n"),
      )
      .unwrap();
      let partitions = if disk == "sdc" { 2 } else { 1 };
      for number in 1..=partitions {
        let part = format!("{disk}{number}");
        add(
          root,
          &part,
          &format!("{dir}/{part}"),
          &format!("8:{}", minor + number),
        );
        fs::write(root.join(&dir).join(&part).join("partition"), "1\n").unwrap();
      }
    }
    add(root, "dm-0", "devices/virtual/block/dm-0", "254:0");
    let class = root.join("class/block");
    symlink("../sdc1", class.join("dm-0/slaves/sdc1")).unwrap();
    symlink("../dm-0", class.join("sdc1/holders/dm-0")).unwrap();
    Sysfs::at(root)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn follows_partitions_and_layers() {
    let dir = tempfile::tempdir().unwrap();
    let sysfs = fake::sysfs(dir.path());
    let names = |set: BTreeSet<String>| set.into_iter().collect::<Vec<_>>().join(" ");

    assert_eq!(names(sysfs.dependents("sdc")), "dm-0 sdc sdc1 sdc2");
    assert_eq!(names(sysfs.dependents("sdc2")), "sdc2");
    assert_eq!(names(sysfs.backing_disks("dm-0")), "dm-0 sdc");
    assert_eq!(sysfs.name_of("8:33").as_deref(), Some("sdc1"));
    assert_eq!(sysfs.device_type("sdc1"), DeviceType::Hdd);
    assert_eq!(sysfs.device_type("sda1"), DeviceType::Ssd);
    assert_eq!(sysfs.device_type("missing"), DeviceType::Unknown);
  }
}
