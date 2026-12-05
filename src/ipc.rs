use std::ffi::CString;
use std::sync::mpsc;
use std::thread;
use std::fs::File;
use std::io::Read;

pub struct Ipc {
  path: String,
  rx: mpsc::Receiver<String>,
}

impl Ipc {
  pub fn new(path: String) -> Self {
		let (mut tx, rx) = mpsc::channel();
		let thread_path = path.clone();
		thread::spawn(move || {
  		loop {
				read_and_send(
  				&thread_path,
  				&mut tx,
				);
  		}
		});
    Self {
      path,
      rx,
    }
  }

  pub fn path(&self) -> &str {
    &self.path
  }

  pub fn poll(&mut self) -> Option<String> {
    self.rx.try_recv().ok()
  }
}

fn read_and_send(
  path: &str,
  tx: &mut mpsc::Sender<String>,
) {
	let mut contents = String::new();
  let c_path = CString::new(path.to_string())
    .expect("failed to convert fifo path to cstr");
  unsafe {
    libc::mkfifo(c_path.as_ptr(), 0o644);
  }
  let mut file = File::open(path)
    .expect("failed to open fifo");
	file.read_to_string(&mut contents)
  	.expect("failed to read fifo");
	tx.send(contents)
  	.expect("failed to send fifo data");
}
