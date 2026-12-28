//! Graphical mode: one window for confirmation, progress and result.
//!
//! The event loop needs the main thread and can only be created once per process, so the
//! operation runs in a worker thread and talks to the window through [`Handle`]. The worker
//! starts after the window exists: without a display nothing is touched.

mod app;

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};

use self::app::App;

const REFRESH_INTERVAL: Duration = Duration::from_millis(50);

/// Question shown before a destructive operation.
#[derive(Debug, Clone, Default)]
pub struct Prompt {
  pub title: String,
  pub details: Vec<String>,
  pub warnings: Vec<String>,
  /// Text to be typed before the operation can be accepted.
  pub phrase: Option<String>,
  pub accept: &'static str,
}

/// Result shown when the operation ends.
#[derive(Debug, Clone, Default)]
pub struct Outcome {
  pub success: bool,
  pub headline: String,
  pub processed: Vec<String>,
  pub problems: Vec<String>,
  pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
enum Event {
  Confirm(Prompt),
  Progress { label: String, fraction: f32 },
  Finished(Outcome),
}

/// Worker side of the window.
#[derive(Debug)]
pub struct Handle {
  events: UnboundedSender<Event>,
  answers: Mutex<mpsc::Receiver<bool>>,
  canceled: Arc<AtomicBool>,
  created: Instant,
  /// Milliseconds after `created` of the last progress event.
  last_progress: AtomicU64,
}

impl Handle {
  fn send(&self, event: Event) {
    // Fails only when the window is gone, which `canceled` and `confirm` report.
    let _ = self.events.unbounded_send(event);
  }

  /// Whether the user closed the window.
  pub fn canceled(&self) -> bool {
    self.canceled.load(Ordering::Relaxed)
  }

  /// Waits for the answer. A closed window is a refusal.
  pub fn confirm(&self, prompt: Prompt) -> bool {
    if self.canceled() {
      return false;
    }
    self.send(Event::Confirm(prompt));
    let answers = self.answers.lock().unwrap_or_else(PoisonError::into_inner);
    answers.recv().unwrap_or(false) && !self.canceled()
  }

  pub fn progress(&self, label: &str, done: u64, total: u64) {
    let now = self.created.elapsed().as_millis() as u64;
    let last = self.last_progress.load(Ordering::Relaxed);
    if done < total && last != 0 && now.saturating_sub(last) < REFRESH_INTERVAL.as_millis() as u64 {
      return;
    }
    self.last_progress.store(now.max(1), Ordering::Relaxed);
    let fraction = if total == 0 {
      1.0
    } else {
      (done as f64 / total as f64).min(1.0) as f32
    };
    self.send(Event::Progress {
      label: label.to_string(),
      fraction,
    });
  }
}

type Job = Box<dyn FnOnce() + Send>;

/// Work that was not started yet, with the events it will send.
type Pending = Arc<Mutex<Option<(Job, UnboundedReceiver<Event>)>>>;

/// Window side of the worker. The job is taken when the window opens.
#[derive(Clone)]
struct Link {
  job: Pending,
  answers: mpsc::Sender<bool>,
  canceled: Arc<AtomicBool>,
  started: Arc<AtomicBool>,
}

fn connect<T: Send + 'static>(
  work: impl FnOnce(Arc<Handle>) -> T + Send + 'static,
  describe: fn(&T) -> Outcome,
) -> (Link, mpsc::Receiver<T>) {
  let (events, receiver) = unbounded();
  let (answers, answers_receiver) = mpsc::channel();
  let (result, result_receiver) = mpsc::channel();
  let canceled = Arc::new(AtomicBool::new(false));
  let handle = Arc::new(Handle {
    events,
    answers: Mutex::new(answers_receiver),
    canceled: canceled.clone(),
    created: Instant::now(),
    last_progress: AtomicU64::new(0),
  });
  let job: Job = Box::new(move || {
    let value = work(handle.clone());
    handle.send(Event::Finished(describe(&value)));
    let _ = result.send(value);
  });
  let link = Link {
    job: Arc::new(Mutex::new(Some((job, receiver)))),
    answers,
    canceled,
    started: Arc::new(AtomicBool::new(false)),
  };
  (link, result_receiver)
}

fn has_display() -> bool {
  ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY"]
    .iter()
    .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

/// Runs `work` behind a window and returns its result after the window is closed.
pub fn run<T: Send + 'static>(
  work: impl FnOnce(Arc<Handle>) -> T + Send + 'static,
  describe: fn(&T) -> Outcome,
) -> Result<T, String> {
  if !has_display() {
    return Err("cannot open a window: no graphical session (WAYLAND_DISPLAY or DISPLAY)".into());
  }
  let (link, result) = connect(work, describe);
  let (started, canceled) = (link.started.clone(), link.canceled.clone());

  // winit and iced panic when the display refuses the connection. Before the work starts that
  // is an ordinary error, so the panic message is replaced by the one below.
  let default_hook = panic::take_hook();
  let quiet = started.clone();
  panic::set_hook(Box::new(move |info| {
    if quiet.load(Ordering::Relaxed) {
      default_hook(info);
    }
  }));
  let closed = panic::catch_unwind(AssertUnwindSafe(|| {
    app::open(move || App::new(link.clone()))
  }));

  // However the window ended, the worker must not wait for it.
  canceled.store(true, Ordering::Relaxed);
  if !started.load(Ordering::Relaxed) {
    return Err(match closed {
      Ok(Err(err)) => format!("cannot open a window: {err}"),
      _ => "cannot open a window: the display refused the connection".into(),
    });
  }
  result
    .recv()
    .map_err(|_| "the operation ended unexpectedly".into())
}
