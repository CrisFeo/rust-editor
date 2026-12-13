use crate::*;
use std::ffi::CString;
use std::sync::mpsc;
use std::thread;
use std::fs::{File, remove_file};
use std::io::Read;
use std::process;
use std::env;

pub struct Ipc {
  path: String,
}

impl Drop for Ipc {
  fn drop(&mut self) {
    let _ = remove_file(&self.path);
  }
}

impl Ipc {
  pub fn new(tx: mpsc::Sender<BusEvent>) -> Self {
    let pid = process::id();
    let name = format!("rust_editor_{pid}.fifo");
    let path = env::temp_dir()
      .join(name)
      .into_string()
      .expect("failed to construct ipc fifo path");
    let _ = remove_file(&path);
    start_processor_thread(path.clone(), tx);
    Self { path }
  }

  pub fn path(&self) -> &str {
    &self.path
  }
}

fn start_processor_thread(
  path: String,
  tx: mpsc::Sender<BusEvent>,
) {
  thread::spawn(move || {
    loop {
      let mut contents = String::new();
      let c_path = CString::new(path.to_string())
        .expect("failed to convert fifo path to cstr");
      unsafe {
        libc::mkfifo(c_path.as_ptr(), 0o644);
      }
      let mut file = File::open(&path)
        .expect("failed to open fifo");
      file.read_to_string(&mut contents)
        .expect("failed to read fifo");
      let keys = Key::from_input(&contents);
      tx.send(BusEvent::Keys(keys))
        .expect("failed to send fifo data");
    }
  });
}
