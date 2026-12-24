use super::libc_utils::{create_pipe, ping_fd, read_fd};
use super::resize_handler::ResizeHandler;
use super::terminal::RawEvent;
use std::error::Error;
use std::mem::ManuallyDrop;
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct StdinReader {
  is_suspended: bool,
  // the order of these matters: the handle has to be last so it
  // gets joined after the close is sent for the suspend pipe
  _resize_handler: ResizeHandler,
  suspend_write_fd: OwnedFd,
  resume_write_fd: OwnedFd,
  _handle: JoinOnDrop<()>,
  rx: mpsc::Receiver<RawEvent>,
}

impl StdinReader {
  pub fn create() -> Result<Self> {
    let (resize_read_fd, resize_write_fd) = create_pipe(false)?;
    let resize_handler = ResizeHandler::create(resize_write_fd)?;
    let (suspend_read_fd, suspend_write_fd) =
      create_pipe(false)?;
    let (resume_read_fd, resume_write_fd) = create_pipe(true)?;
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
      poll_stdin_with_suspension(
        suspend_read_fd,
        resume_read_fd,
        resize_read_fd,
        tx,
      );
    });
    let handle = JoinOnDrop::new(handle);
    Ok(Self {
      is_suspended: false,
      _resize_handler: resize_handler,
      suspend_write_fd,
      resume_write_fd,
      _handle: handle,
      rx,
    })
  }

  pub fn suspend(&mut self) -> Result<()> {
    if self.is_suspended {
      return Err("already suspended".into());
    }
    ping_fd(self.suspend_write_fd.as_raw_fd())?;
    self.is_suspended = true;
    Ok(())
  }

  pub fn resume(&mut self) -> Result<()> {
    if !self.is_suspended {
      return Err("not suspended".into());
    }
    ping_fd(self.resume_write_fd.as_raw_fd())?;
    self.is_suspended = false;
    Ok(())
  }

  pub fn poll(&mut self) -> Option<RawEvent> {
    self.rx.recv().ok()
  }
}

fn poll_stdin_with_suspension(
  suspend_fd: OwnedFd,
  resume_fd: OwnedFd,
  resize_fd: OwnedFd,
  tx: mpsc::Sender<RawEvent>,
) {
  let mut descriptors = [
    libc::pollfd {
      fd: libc::STDIN_FILENO,
      events: libc::POLLIN,
      revents: 0,
    },
    libc::pollfd {
      fd: suspend_fd.as_raw_fd(),
      events: libc::POLLIN,
      revents: 0,
    },
    libc::pollfd {
      fd: resize_fd.as_raw_fd(),
      events: libc::POLLIN,
      revents: 0,
    },
  ];
  let stdin_index = 0;
  let suspend_index = 1;
  let resize_index = 2;
  fn check_event(
    descriptor: &libc::pollfd,
    events: libc::c_short,
  ) -> bool {
    descriptor.revents & events != 0
  }
  let mut buffer = [0u8; 64];
  let mut pending = vec![];
  loop {
    let result = unsafe {
      libc::poll(
        descriptors.as_mut_ptr(),
        descriptors.len() as libc::nfds_t,
        -1,
      )
    };
    if result < 0 {
      continue;
    }
    if check_event(&descriptors[resize_index], libc::POLLIN) {
      read_fd(descriptors[resize_index].fd, &mut buffer)
        .expect("input loop should drain resize pipe");
      tx.send(RawEvent::Resize)
        .expect("should be able to send stdin bytes to channel");
    }
    if check_event(&descriptors[suspend_index], libc::POLLHUP) {
      break;
    };
    if check_event(&descriptors[suspend_index], libc::POLLIN) {
      read_fd(descriptors[suspend_index].fd, &mut buffer)
        .expect("input loop should drain suspend pipe");
      read_fd(resume_fd.as_raw_fd(), &mut buffer)
        .expect("input loop should block on resume pipe");
    }
    if check_event(&descriptors[stdin_index], libc::POLLIN) {
      let count =
        read_fd(descriptors[stdin_index].fd, &mut buffer)
          .expect("input loop should read from stdin");
      if count > 0 {
        pending.extend_from_slice(&buffer[..count as usize]);
        match std::str::from_utf8(&pending) {
          Ok(valid) => {
            let valid = valid.to_owned();
            pending.clear();
            tx.send(RawEvent::Stdin(valid)).expect(
              "should be able to send stdin bytes to channel",
            );
          }
          Err(e) => {
            if e.error_len().is_some() {
              panic!("invalid utf8 byte sequence on stdin");
            }
            let valid_len = e.valid_up_to();
            let valid = unsafe {
              std::str::from_utf8_unchecked(
                &pending[..valid_len],
              )
            };
            let valid = valid.to_owned();
            pending.drain(..valid_len);
            tx.send(RawEvent::Stdin(valid)).expect(
              "should be able to send stdin bytes to channel",
            );
          }
        }
      }
    }
  }
}

struct JoinOnDrop<T>(ManuallyDrop<JoinHandle<T>>);

impl<T> Drop for JoinOnDrop<T> {
  fn drop(&mut self) {
    let handle = unsafe { ManuallyDrop::take(&mut self.0) };
    let _ = handle.join();
  }
}

impl<T> JoinOnDrop<T> {
  pub fn new(handle: JoinHandle<T>) -> Self {
    Self(ManuallyDrop::new(handle))
  }
}
