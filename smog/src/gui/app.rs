//! State and drawing of the window.

use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use iced::theme::Palette;
use iced::widget::{
  Column, button, column, container, operation, progress_bar, row, scrollable, space, text,
  text_input,
};
use iced::{Center, Color, Element, Fill, Subscription, Task, Theme, color, window};

use super::{Event, Link, Outcome, Prompt};
use crate::config::APP_NAME;

const PHRASE_INPUT: &str = "phrase";

/// Longer lists are cut: drawing every line of a large folder would freeze the window.
const MAX_LINES: usize = 500;

#[derive(Debug, Clone)]
enum Message {
  Opened,
  Worker(Event),
  /// The worker ended, with or without a result.
  WorkerGone,
  PhraseChanged(String),
  Accept,
  Refuse,
  CloseRequested,
}

#[derive(Debug)]
enum Screen {
  Starting,
  Confirm { prompt: Prompt, input: String },
  Working { label: String, fraction: f32 },
  Finished(Outcome),
}

pub struct App {
  link: Link,
  screen: Screen,
  /// The user closed the window; it goes away when the worker stops.
  closing: bool,
}

/// Opens the window and blocks until it is closed.
pub fn open(boot: impl Fn() -> App + 'static) -> iced::Result {
  iced::application(
    // The boot task runs once the window is open.
    move || (boot(), Task::done(Message::Opened)),
    App::update,
    App::view,
  )
  .title(APP_NAME)
  .theme(|_: &App| theme())
  .subscription(|_: &App| -> Subscription<Message> {
    window::close_requests().map(|_| Message::CloseRequested)
  })
  .exit_on_close_request(false)
  .window_size((680.0, 460.0))
  .centered()
  .run()
}

fn theme() -> Theme {
  Theme::custom(
    "Smog",
    Palette {
      background: color!(0x121212),
      text: color!(0xf0f0f0),
      primary: color!(0xc8c8c8),
      success: color!(0x7fc88f),
      warning: color!(0xffc14e),
      danger: color!(0xe05050),
    },
  )
}

impl App {
  pub fn new(link: Link) -> Self {
    Self {
      link,
      screen: Screen::Starting,
      closing: false,
    }
  }

  fn update(&mut self, message: Message) -> Task<Message> {
    match message {
      Message::Opened => return self.start(),
      Message::Worker(Event::Confirm(prompt)) => {
        if self.closing {
          self.answer(false);
          return Task::none();
        }
        let input = String::new();
        self.screen = Screen::Confirm { prompt, input };
        return operation::focus(PHRASE_INPUT);
      }
      Message::Worker(Event::Progress { label, fraction }) => {
        self.screen = Screen::Working { label, fraction };
      }
      Message::Worker(Event::Finished(outcome)) => {
        if self.closing {
          return iced::exit();
        }
        self.screen = Screen::Finished(outcome);
      }
      Message::WorkerGone => {
        if !matches!(self.screen, Screen::Finished(_)) {
          return iced::exit();
        }
      }
      Message::PhraseChanged(value) => {
        if let Screen::Confirm { input, .. } = &mut self.screen {
          *input = value;
        }
      }
      Message::Accept => {
        if self.can_accept() {
          self.answer(true);
          self.screen = Screen::Starting;
        }
      }
      Message::Refuse => self.refuse(),
      Message::CloseRequested => {
        if matches!(self.screen, Screen::Finished(_)) {
          return iced::exit();
        }
        self.closing = true;
        self.link.canceled.store(true, Ordering::Relaxed);
        self.refuse();
      }
    }
    Task::none()
  }

  fn start(&self) -> Task<Message> {
    let mut job = self.link.job.lock().unwrap_or_else(PoisonError::into_inner);
    let Some((job, events)) = job.take() else {
      return Task::none();
    };
    self.link.started.store(true, Ordering::Relaxed);
    std::thread::spawn(job);
    Task::run(events, Message::Worker).chain(Task::done(Message::WorkerGone))
  }

  /// Answers "no" to a pending question.
  fn refuse(&mut self) {
    if matches!(self.screen, Screen::Confirm { .. }) {
      self.answer(false);
      self.screen = Screen::Starting;
    }
  }

  fn answer(&self, accepted: bool) {
    // Fails only when the worker is gone, which ends the window by itself.
    let _ = self.link.answers.send(accepted);
  }

  fn can_accept(&self) -> bool {
    match &self.screen {
      Screen::Confirm { prompt, input } => prompt
        .phrase
        .as_ref()
        .is_none_or(|phrase| input.trim() == phrase),
      _ => false,
    }
  }

  fn view(&self) -> Element<'_, Message> {
    let content = match &self.screen {
      Screen::Starting => column![text(self.status("Working...")).size(20)],
      Screen::Working { label, fraction } => column![
        text(self.status("Destroying data...")).size(20),
        text(label),
        progress_bar(0.0..=1.0, *fraction),
        text(format!("{:.0}%", (fraction * 100.0).floor())),
      ],
      Screen::Confirm { prompt, input } => self.confirm_view(prompt, input),
      Screen::Finished(outcome) => finished_view(outcome),
    };
    container(content.spacing(14))
      .padding(24)
      .width(Fill)
      .height(Fill)
      .into()
  }

  fn status(&self, status: &'static str) -> &'static str {
    if self.closing {
      "Stopping, please wait..."
    } else {
      status
    }
  }

  fn confirm_view<'a>(&'a self, prompt: &'a Prompt, input: &'a str) -> Column<'a, Message> {
    let accept = self.can_accept().then_some(Message::Accept);
    let details = column(prompt.details.iter().map(|line| text(line).into()))
      .extend(prompt.warnings.iter().map(|line| warning(line)))
      .spacing(8)
      .width(Fill);
    let mut content = column![
      text(&prompt.title).size(20),
      scrollable(details).height(Fill)
    ];
    if let Some(phrase) = &prompt.phrase {
      content = content
        .push(text(format!("Type \"{phrase}\" to continue:")))
        .push(
          text_input("", input)
            .id(PHRASE_INPUT)
            .on_input(Message::PhraseChanged)
            .on_submit_maybe(accept.clone()),
        );
    }
    content.push(
      row![
        space::horizontal(),
        button("Cancel")
          .style(button::secondary)
          .on_press(Message::Refuse),
        button(prompt.accept)
          .style(button::danger)
          .on_press_maybe(accept),
      ]
      .spacing(10)
      .align_y(Center),
    )
  }
}

fn colored(line: &str, pick: fn(Palette) -> Color) -> Element<'_, Message> {
  text(line)
    .style(move |theme: &Theme| text::Style {
      color: Some(pick(theme.palette())),
    })
    .into()
}

fn warning(line: &str) -> Element<'_, Message> {
  colored(line, |palette| palette.warning)
}

fn finished_view(outcome: &Outcome) -> Column<'_, Message> {
  let headline_color: fn(Palette) -> Color = if outcome.success {
    |palette| palette.success
  } else {
    |palette| palette.warning
  };
  let problems = outcome.problems.iter().take(MAX_LINES);
  let processed = outcome.processed.iter().take(MAX_LINES);
  let hidden = outcome.problems.len().saturating_sub(MAX_LINES)
    + outcome.processed.len().saturating_sub(MAX_LINES);

  let mut lines = column(problems.map(|line| colored(line, |palette| palette.danger)))
    .extend(outcome.warnings.iter().map(|line| warning(line)))
    .extend(processed.map(|line| text(line).into()))
    .spacing(4)
    .width(Fill);
  if hidden > 0 {
    lines = lines.push(text(format!("... and {hidden} more")));
  }
  column![
    colored(&outcome.headline, headline_color),
    scrollable(lines).height(Fill),
    row![
      space::horizontal(),
      button("Close").on_press(Message::CloseRequested)
    ],
  ]
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::gui::{Handle, connect};
  use std::sync::Arc;
  use std::sync::mpsc::Receiver;

  fn app(work: impl FnOnce(Arc<Handle>) -> bool + Send + 'static) -> (App, Receiver<bool>) {
    let (link, result) = connect(work, |_| Outcome::default());
    (App::new(link), result)
  }

  fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
  }

  fn device_prompt() -> Prompt {
    Prompt {
      phrase: Some("WIPE /dev/sdx".into()),
      ..Prompt::default()
    }
  }

  /// A window on a worker that asks for the confirmation of a device.
  fn asking() -> (App, Receiver<bool>) {
    let (mut app, result) = app(|handle| handle.confirm(device_prompt()));
    send(&mut app, Message::Opened);
    send(&mut app, Message::Worker(Event::Confirm(device_prompt())));
    (app, result)
  }

  #[test]
  fn work_starts_only_when_the_window_opens() {
    let (mut app, result) = app(|_| true);
    assert!(!app.link.started.load(Ordering::Relaxed));
    assert!(result.try_recv().is_err());
    send(&mut app, Message::Opened);
    assert_eq!(result.recv(), Ok(true));
  }

  #[test]
  fn device_needs_the_exact_phrase() {
    let (mut app, result) = asking();
    for wrong in ["", "WIPE", "wipe /dev/sdx", "WIPE /dev/sdy"] {
      send(&mut app, Message::PhraseChanged(wrong.into()));
      send(&mut app, Message::Accept);
      assert!(matches!(app.screen, Screen::Confirm { .. }), "{wrong}");
    }
    assert!(result.try_recv().is_err());
    send(&mut app, Message::PhraseChanged(" WIPE /dev/sdx ".into()));
    send(&mut app, Message::Accept);
    assert_eq!(result.recv(), Ok(true));
  }

  #[test]
  fn cancel_and_close_refuse_the_operation() {
    for message in [Message::Refuse, Message::CloseRequested] {
      let (mut app, result) = asking();
      send(&mut app, Message::PhraseChanged("WIPE /dev/sdx".into()));
      send(&mut app, message);
      assert_eq!(result.recv(), Ok(false));
    }
  }

  #[test]
  fn closing_during_the_work_tells_the_worker() {
    let (mut app, result) = app(|handle| {
      while !handle.canceled() {
        std::thread::yield_now();
      }
      // A later question must not wait for a window that is going away.
      handle.confirm(device_prompt())
    });
    send(&mut app, Message::Opened);
    let progress = Event::Progress {
      label: "file".into(),
      fraction: 0.5,
    };
    send(&mut app, Message::Worker(progress));
    send(&mut app, Message::CloseRequested);
    assert!(app.closing);
    assert_eq!(result.recv(), Ok(false));
  }
}
