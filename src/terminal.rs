use crate::*;
use std::error::Error;
use std::io::Write;
use std::sync::mpsc;

struct RawToBusSender(mpsc::Sender<BusEvent>);

impl RawEventSender for RawToBusSender {
  fn send(&self, event: RawEvent) -> Result<(), Box<dyn Error>> {
    let event = match event {
      RawEvent::Resize => BusEvent::Redraw,
      RawEvent::Stdin(input) => {
        BusEvent::Keys(Key::from_input(&input))
      }
    };
    self.0.send(event)?;
    Ok(())
  }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Cell {
  Unknown,
  Unchanged,
  Changed(char, Option<Color>, Option<Color>),
}

pub struct Terminal {
  raw: RawTerminal,
  width: usize,
  height: usize,
  buffer: Vec<Cell>,
}

impl Terminal {
  pub fn create(
    tx: BusSender,
  ) -> Result<Self, Box<dyn std::error::Error>> {
    let tx = RawToBusSender(tx);
    let raw = RawTerminal::create(tx)?;
    let (width, height) = raw.size()?;
    let mut buffer = Vec::with_capacity(width * height);
    for _ in 0..(width * height) {
      buffer.push(Cell::Unknown);
    }
    Ok(Self {
      raw,
      width,
      height,
      buffer,
    })
  }

  pub fn suspend(&mut self) {
    self
      .raw
      .suspend()
      .expect("should be able to suspend terminal");
  }

  pub fn resume(&mut self) {
    self
      .raw
      .resume()
      .expect("should be able to resume terminal");
  }

  pub fn size(&self) -> (usize, usize) {
    (self.width, self.height)
  }

  pub fn clear(&mut self) {
    let (width, height) = self
      .raw
      .size()
      .expect("should be able to retrieve terminal size");
    self.width = width;
    self.height = height;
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
    x: usize,
    y: usize,
    ch: char,
    bg: Option<Color>,
    fg: Option<Color>,
  ) {
    if x > self.width - 1 || y > self.height - 1 {
      return;
    }
    self.buffer[y * self.width + x] = Cell::Changed(ch, bg, fg)
  }

  pub fn present(&mut self) {
    let output = self.raw.output();
    for y in 0..self.height {
      for x in 0..self.width {
        match self.buffer[y * self.width + x] {
          Cell::Unknown => {
            let x = x + 1;
            let y = y + 1;
            write!(output, "\x1b[{y};{x}H")
              .expect("should move cursor");
            write!(output, "\x1b[1;1H")?; // move to top left
            write!(output, "{}").expect("should set bg");
            write!(output, "{}").expect("should set fg");
            write!(output, "{}")
              .expect("should print character");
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
    output
      .flush()
      .expect("should flush queued output when presenting");
  }
}
