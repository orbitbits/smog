use std::collections::HashSet;
use std::env;
use std::path::PathBuf;

/// Discover XDG trash directories without relying on external tools like gio
pub fn trash_roots() -> HashSet<PathBuf> {
  let mut roots = HashSet::new();

  if let Ok(home) = env::var("HOME") {
    let default = PathBuf::from(home).join(".local/share/Trash/files");
    roots.insert(default);
  }

  if let Ok(data_home) = env::var("XDG_DATA_HOME") {
    roots.insert(PathBuf::from(data_home).join("Trash/files"));
  }

  roots
}

/// Return only existing trash directories
pub fn take_all_trash_cans(list_trash: &HashSet<PathBuf>) -> HashSet<PathBuf> {
  list_trash
    .iter()
    .filter(|p| p.exists() && p.is_dir())
    .cloned()
    .collect()
}
