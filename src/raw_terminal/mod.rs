mod libc_utils;
mod resize_handler;
mod stdin_reader;
mod terminal;

use std::error::Error;
use std::sync::mpsc;

pub use terminal::*;

pub enum RawEvent {
  Resize,
  Stdin(String),
}

pub trait RawEventSender: Send + 'static {
  fn send(&self, event: RawEvent) -> Result<(), Box<dyn Error>>;
}

impl RawEventSender for mpsc::Sender<RawEvent> {
  fn send(&self, event: RawEvent) -> Result<(), Box<dyn Error>> {
    self.send(event)?;
    Ok(())
  }
}
