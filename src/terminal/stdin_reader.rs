use std::error::Error;
use std::io;
use std::os::unix::io::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct StdinReader {
  is_suspended: bool,
  suspend_write_fd: OwnedFd,
  resume_write_fd: OwnedFd,
  handle: Option<JoinHandle<()>>,
  rx: mpsc::Receiver<String>,
}

impl Drop for StdinReader {
  fn drop(&mut self) {
    let result =
      unsafe { libc::close(self.suspend_write_fd.as_raw_fd()) };
    if result < 0 {
      panic!(
        "failed to close suspend write fd: {}",
        io::Error::last_os_error(),
      );
    }
    if let Some(handle) = self.handle.take() {
      handle
        .join()
        .expect("should join input thread without error");
    }
  }
}

impl StdinReader {
  pub fn create() -> Result<Self> {
    let (suspend_read_fd, suspend_write_fd) =
      create_pipe(false)?;
    let (resume_read_fd, resume_write_fd) = create_pipe(true)?;
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
      poll_stdin_with_suspension(
        suspend_read_fd,
        resume_read_fd,
        tx,
      );
    });
    let handle = Some(handle);
    Ok(Self {
      is_suspended: false,
      suspend_write_fd,
      resume_write_fd,
      handle,
      rx,
    })
  }

  pub fn suspend(&mut self) -> Result<()> {
    if self.is_suspended {
      return Err("already suspended".into());
    }
    let data = [1];
    let result = unsafe {
      libc::write(
        self.suspend_write_fd.as_raw_fd(),
        data.as_ptr().cast(),
        data.len(),
      )
    };
    if result < 0 {
      return Err(io::Error::last_os_error().into());
    }
    self.is_suspended = true;
    Ok(())
  }

  pub fn resume(&mut self) -> Result<()> {
    if !self.is_suspended {
      return Err("not suspended".into());
    }
    let data = [1];
    let result = unsafe {
      libc::write(
        self.resume_write_fd.as_raw_fd(),
        data.as_ptr().cast(),
        data.len(),
      )
    };
    if result < 0 {
      return Err(io::Error::last_os_error().into());
    }
    self.is_suspended = false;
    Ok(())
  }

  pub fn poll(&mut self) -> Option<String> {
    self.rx.recv().ok()
  }
}

fn create_pipe(block: bool) -> io::Result<(OwnedFd, OwnedFd)> {
  let mut fds: [RawFd; 2] = [0; 2];
  let flags = if block {
    libc::O_CLOEXEC
  } else {
    libc::O_NONBLOCK | libc::O_CLOEXEC
  };
  let result = unsafe { libc::pipe2(fds.as_mut_ptr(), flags) };
  if result < 0 {
    return Err(io::Error::last_os_error());
  }
  let read_fd = unsafe { OwnedFd::from_raw_fd(fds[0]) };
  let write_fd = unsafe { OwnedFd::from_raw_fd(fds[1]) };
  Ok((read_fd, write_fd))
}

fn poll_stdin_with_suspension(
  suspend_fd: OwnedFd,
  resume_fd: OwnedFd,
  tx: mpsc::Sender<String>,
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
  ];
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
    let hangup_for_suspend =
      descriptors[1].revents & libc::POLLHUP != 0;
    if hangup_for_suspend {
      break;
    };
    let woke_for_suspend =
      descriptors[1].revents & libc::POLLIN != 0;
    if woke_for_suspend {
      unsafe {
        libc::read(
          suspend_fd.as_raw_fd(),
          buffer.as_mut_ptr() as *mut libc::c_void,
          buffer.len(),
        )
      };
      unsafe {
        libc::read(
          resume_fd.as_raw_fd(),
          buffer.as_mut_ptr() as *mut libc::c_void,
          buffer.len(),
        );
      }
    }
    let woke_for_stdin =
      descriptors[0].revents & libc::POLLIN != 0;
    if woke_for_stdin {
      let count = unsafe {
        libc::read(
          libc::STDIN_FILENO,
          buffer.as_mut_ptr() as *mut libc::c_void,
          buffer.len(),
        )
      };
      if count > 0 {
        pending.extend_from_slice(&buffer[..count as usize]);
        match std::str::from_utf8(&pending) {
          Ok(valid) => {
            let valid = valid.to_owned();
            pending.clear();
            tx.send(valid).expect(
              "should be able to send stdin bytes to channel",
            );
          }
          Err(e) => {
            if e.error_len().is_some() {
              // TODO make this better about reporting failure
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
            tx.send(valid).expect(
              "should be able to send stdin bytes to channel",
            );
          }
        }
      }
    }
  }
}
