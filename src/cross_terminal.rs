use crate::*;
use crossterm::event::{
  read, DisableMouseCapture, EnableMouseCapture,
  Event as CrosstermEvent, KeyCode, KeyModifiers,
  MouseEventKind,
};
use crossterm::style::{
  Print, ResetColor, SetBackgroundColor, SetForegroundColor,
};
use crossterm::terminal::ClearType;
use crossterm::{cursor, execute, queue, terminal};
use gag::Hold;
use std::io::{self, BufWriter, Stdout, Write};
use std::thread;

impl From<Color> for crossterm::style::Color {
  fn from(c: Color) -> Self {
    match c {
      Color::DarkGrey => crossterm::style::Color::DarkGrey,
      Color::Black => crossterm::style::Color::Black,
      Color::Red => crossterm::style::Color::Red,
      Color::DarkRed => crossterm::style::Color::DarkRed,
      Color::Green => crossterm::style::Color::Green,
      Color::DarkGreen => crossterm::style::Color::DarkGreen,
      Color::Yellow => crossterm::style::Color::Yellow,
      Color::DarkYellow => crossterm::style::Color::DarkYellow,
      Color::Blue => crossterm::style::Color::Blue,
      Color::DarkBlue => crossterm::style::Color::DarkBlue,
      Color::Magenta => crossterm::style::Color::Magenta,
      Color::DarkMagenta => crossterm::style::Color::DarkMagenta,
      Color::Cyan => crossterm::style::Color::Cyan,
      Color::DarkCyan => crossterm::style::Color::DarkCyan,
      Color::White => crossterm::style::Color::White,
      Color::Grey => crossterm::style::Color::Grey,
      Color::Rgb(r, g, b) => (r, g, b).into(),
    }
  }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Cell {
  Unknown,
  Unchanged,
  Changed(char, Option<Color>, Option<Color>),
}

pub enum Event {
  Redraw,
  Key(Key),
}

pub struct Terminal {
  _held_stderr: Hold,
  output: BufWriter<Stdout>,
  buffer: Vec<Cell>,
  width: usize,
  height: usize,
  current_cursor: (usize, usize),
  current_bg: Option<Color>,
  current_fg: Option<Color>,
}

impl Terminal {
  pub fn create(tx: BusSender) -> Self {
    let held_stderr =
      gag::Hold::stderr().expect("should gag stderr");
    let mut output =
      BufWriter::with_capacity(1 << 14, io::stdout());
    enter_controlled_terminal(&mut output);
    queue!(output, terminal::Clear(ClearType::All))
      .expect("should clear screen");
    queue!(output, cursor::MoveTo(0, 0))
      .expect("should move cursor when setting up");
    queue!(output, ResetColor)
      .expect("should reset colors when setting up");
    queue!(output, EnableMouseCapture)
      .expect("should enable mouse when setting up");
    output
      .flush()
      .expect("should flush queued output when setting up");
    let (width, height) = {
      let (width, height) =
        terminal::size().expect("should retrieve terminal size");
      (width as usize, height as usize)
    };
    let mut buffer = Vec::with_capacity(width * height);
    for _ in 0..(width * height) {
      buffer.push(Cell::Unknown);
    }
    start_processor_thread(tx);
    Self {
      _held_stderr: held_stderr,
      output,
      buffer,
      width,
      height,
      current_cursor: (0, 0),
      current_bg: None,
      current_fg: None,
    }
  }

  pub fn size(&self) -> (usize, usize) {
    (self.width, self.height)
  }

  pub fn suspend(&mut self) {
    leave_controlled_terminal(&mut self.output, false);
    unsafe { libc::raise(libc::SIGTSTP) };
    enter_controlled_terminal(&mut self.output);
    let size = terminal::window_size()
      .expect("should retrieve size after resume");
    self.width = size.columns as usize;
    self.height = size.rows as usize;
    self.buffer.resize(self.width * self.height, Cell::Unknown);
  }

  pub fn clear(&mut self) {
    let blank = Cell::Changed(' ', None, None);
    for cell in &mut self.buffer {
      if *cell == blank {
        *cell = Cell::Unchanged;
      } else {
        *cell = blank;
      }
    }
  }

  pub fn draw(
    &mut self,
    row: usize,
    col: usize,
    ch: char,
    bg: Option<Color>,
    fg: Option<Color>,
  ) {
    if row >= self.height || col >= self.width {
      return;
    }
    self.buffer[row * self.width + col] =
      Cell::Changed(ch, bg, fg);
    if col < self.width {
      self.current_cursor = (row, col + 1);
    } else {
      self.current_cursor = (row + 1, col);
    }
  }

  fn set_cursor(&mut self, row: usize, col: usize) {
    if (row, col) != self.current_cursor {
      queue!(
        self.output,
        cursor::MoveTo(col as u16, row as u16)
      )
      .expect("should move cursor");
      self.current_cursor = (row, col);
    }
  }

  fn set_bg(&mut self, color: Option<Color>) {
    if color != self.current_bg {
      if let Some(color) = color {
        queue!(self.output, SetBackgroundColor(color.into()))
          .expect("should set background color");
      } else {
        queue!(self.output, ResetColor)
          .expect("should reset colors");
        if let Some(color) = self.current_fg {
          queue!(self.output, SetForegroundColor(color.into()))
            .expect("should reset other color");
        }
      }
      self.current_bg = color;
    }
  }

  fn set_fg(&mut self, color: Option<Color>) {
    if color != self.current_fg {
      if let Some(color) = color {
        queue!(self.output, SetForegroundColor(color.into()))
          .expect("should set foreground color");
      } else {
        queue!(self.output, ResetColor)
          .expect("should reset colors");
        if let Some(color) = self.current_bg {
          queue!(self.output, SetBackgroundColor(color.into()))
            .expect("should reset other color");
        }
      }
      self.current_fg = color;
    }
  }

  pub fn present(&mut self) {
    for row in 0..self.height {
      for col in 0..self.width {
        match self.buffer[row * self.width + col] {
          Cell::Unknown => {
            self.set_cursor(row, col);
            self.set_bg(None);
            self.set_fg(None);
            queue!(self.output, Print(' '))
              .expect("should queue printing character");
          }
          Cell::Unchanged => {}
          Cell::Changed(ch, bg, fg) => {
            self.set_cursor(row, col);
            self.set_bg(bg);
            self.set_fg(fg);
            queue!(self.output, Print(ch))
              .expect("should queue printing character");
          }
        }
      }
    }
    self
      .output
      .flush()
      .expect("should flush queued output when presenting");
  }
}

impl Drop for Terminal {
  fn drop(&mut self) {
    leave_controlled_terminal(&mut self.output, false);
    self
      .output
      .flush()
      .expect("should flush queued output when dropping");
  }
}

pub fn enter_controlled_terminal(
  output: &mut impl std::io::Write,
) {
  terminal::enable_raw_mode().expect("should enable raw mode");
  execute!(output, terminal::EnterAlternateScreen)
    .expect("should enter alternate screen");
  execute!(output, cursor::Hide).expect("should hide cursor");
  execute!(output, EnableMouseCapture)
    .expect("should enable mouse");
}

pub fn leave_controlled_terminal(
  output: &mut impl std::io::Write,
  stay_on_alt_screen: bool,
) {
  execute!(output, DisableMouseCapture)
    .expect("should disable mouse");
  execute!(output, cursor::Show).expect("should show cursor");
  if !stay_on_alt_screen {
    execute!(output, terminal::LeaveAlternateScreen)
      .expect("should leave alternate screen");
  }
  terminal::disable_raw_mode().expect("should disable raw mode");
}

fn start_processor_thread(tx: BusSender) {
  thread::spawn(move || loop {
    let event = read().expect("should read input");
    let event = match event {
      CrosstermEvent::Mouse(event) => match event.kind {
        MouseEventKind::ScrollUp => {
          Some(BusEvent::Keys(vec![Key::Up]))
        }
        MouseEventKind::ScrollDown => {
          Some(BusEvent::Keys(vec![Key::Down]))
        }
        MouseEventKind::ScrollLeft => {
          Some(BusEvent::Keys(vec![Key::Left]))
        }
        MouseEventKind::ScrollRight => {
          Some(BusEvent::Keys(vec![Key::Right]))
        }
        _ => None,
      },
      CrosstermEvent::Key(event) => match event.code {
        KeyCode::Backspace => {
          Some(BusEvent::Keys(vec![Key::Backspace]))
        }
        KeyCode::Enter => Some(BusEvent::Keys(vec![Key::Enter])),
        KeyCode::Left => Some(BusEvent::Keys(vec![Key::Left])),
        KeyCode::Right => Some(BusEvent::Keys(vec![Key::Right])),
        KeyCode::Up => Some(BusEvent::Keys(vec![Key::Up])),
        KeyCode::Down => Some(BusEvent::Keys(vec![Key::Down])),
        KeyCode::Tab => Some(BusEvent::Keys(vec![Key::Tab])),
        KeyCode::Esc => Some(BusEvent::Keys(vec![Key::Esc])),
        KeyCode::Char('z')
          if event.modifiers & KeyModifiers::CONTROL
            == KeyModifiers::CONTROL =>
        {
          Some(BusEvent::Suspend)
        }
        KeyCode::Char(c) => {
          Some(BusEvent::Keys(vec![Key::Char(c)]))
        }
        _ => None,
      },
      CrosstermEvent::Resize(_, _) => Some(BusEvent::Redraw),
      _ => None,
    };
    if let Some(event) = event {
      tx.send(event)
        .expect("failed to send terminal input event");
    }
  });
}
