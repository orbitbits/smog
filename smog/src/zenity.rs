//! Zenity dialogs (GUI mode).

use std::io::Write;
use std::process::{Child, ChildStdin, Command, Stdio};

use crate::config::APP_NAME;
use crate::eprintln_safe;

pub fn confirm(message: &str) -> bool {
  let status = Command::new("zenity")
    .arg("--question")
    .arg(format!("--title={APP_NAME} - Confirmation"))
    .arg(format!("--text={message}"))
    .arg("--width=500")
    .status();
  match status {
    Ok(status) => status.success(),
    Err(err) => {
      eprintln_safe!("Failed to execute zenity: {err}");
      false
    }
  }
}

pub struct ProgressDialog {
  child: Child,
  stdin: Option<ChildStdin>,
}

impl ProgressDialog {
  pub fn open() -> std::io::Result<Self> {
    let mut child = Command::new("zenity")
      .arg("--progress")
      .arg(format!("--title={APP_NAME} - Progress"))
      .arg("--text=Starting...")
      .arg("--percentage=0")
      .arg("--auto-close")
      .arg("--width=700")
      .arg("--height=120")
      .stdin(Stdio::piped())
      .stdout(Stdio::null())
      .spawn()?;
    let stdin = child.stdin.take();
    Ok(Self { child, stdin })
  }

  /// Updates the dialog. Returns `false` when it was canceled or closed.
  pub fn update(&mut self, percent: usize, text: &str) -> bool {
    if let Some(stdin) = &mut self.stdin {
      // A write error means the dialog is gone, which the exit status below reports.
      let _ = writeln!(stdin, "# {text}\n{percent}").and_then(|()| stdin.flush());
    }
    !matches!(self.child.try_wait(), Ok(Some(status)) if !status.success())
  }

  pub fn close(mut self) {
    drop(self.stdin.take());
    let _ = self.child.wait();
  }
}

pub fn show_list(title: &str, list: &str) {
  let dialog = Command::new("zenity")
    .arg("--text-info")
    .arg(format!("--title={APP_NAME} - {title}"))
    .arg("--width=700")
    .arg("--height=350")
    .arg("--font=Monospace 10")
    .arg("--ok-label=Understood")
    .arg("--cancel-label=Exit")
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .spawn();
  if let Ok(mut dialog) = dialog {
    if let Some(mut stdin) = dialog.stdin.take() {
      let _ = stdin.write_all(list.as_bytes());
    }
    let _ = dialog.wait();
  }
}
