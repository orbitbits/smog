use std::fmt::Arguments;
/// Output synchronization module for thread-safe printing
/// Ensures clean output from parallel operations
use std::io::{self, Write};
use std::sync::Mutex;

// Global output lock for synchronizing console output between threads
lazy_static::lazy_static! {
  static ref OUTPUT_LOCK: Mutex<()> = Mutex::new(());
}

/// Print a line to stdout with synchronization
pub fn println_safe(args: Arguments) {
  let _guard = OUTPUT_LOCK.lock().unwrap();
  println!("{args}");
  let _ = io::stdout().flush();
}

/// Print to stderr with synchronization
pub fn eprintln_safe(args: Arguments) {
  let _guard = OUTPUT_LOCK.lock().unwrap();
  eprintln!("{args}");
  let _ = io::stdout().flush();
}
