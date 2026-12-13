use crate::*;
use std::sync::mpsc;

pub enum BusEvent {
  Keys(Vec<Key>),
  Redraw,
  Suspend,
}

pub type BusSender = mpsc::Sender<BusEvent>;

pub struct Bus {
  tx: mpsc::Sender<BusEvent>,
  rx: mpsc::Receiver<BusEvent>,
}

impl Default for Bus {
  fn default() -> Self {
    let (tx, rx) = mpsc::channel();
    Self {
      tx,
      rx,
    }
  }

}

impl Bus {
  pub fn split(&mut self) -> BusSender {
    self.tx.clone()
  }

  pub fn poll(&mut self) -> Option<BusEvent> {
    self.rx.recv().ok()
  }
}
