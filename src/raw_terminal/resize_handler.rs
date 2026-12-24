use super::libc_utils::{ping_fd, LibcResult};
use std::error::Error;
use std::io;
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::atomic::{AtomicI32, Ordering};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct ResizeHandler {
  _fd: OwnedFd,
  old_fd: i32,
}

impl Drop for ResizeHandler {
  fn drop(&mut self) {
    RESIZE_WRITE_FD.store(self.old_fd, Ordering::Relaxed);
    uninstall_resize_handler()
      .expect("should uninstall resize handler on drop");
  }
}

impl ResizeHandler {
  pub fn create(fd: OwnedFd) -> Result<Self> {
    install_resize_handler()?;
    let old_fd = RESIZE_WRITE_FD.load(Ordering::Relaxed);
    RESIZE_WRITE_FD.store(fd.as_raw_fd(), Ordering::Relaxed);
    Ok(Self { _fd: fd, old_fd })
  }
}

static RESIZE_WRITE_FD: AtomicI32 = AtomicI32::new(-1);

extern "C" fn handle_sigwinch(_: libc::c_int) {
  let fd = RESIZE_WRITE_FD.load(Ordering::Relaxed);
  if fd != -1 {
    ping_fd(fd).expect("should be able to write to resize pipe");
  }
}

fn install_resize_handler() -> LibcResult<()> {
  let sa = unsafe {
    let mut sa: libc::sigaction = std::mem::zeroed();
    sa.sa_sigaction = handle_sigwinch as *const () as usize;
    sa.sa_flags = libc::SA_RESTART;
    libc::sigemptyset(&mut sa.sa_mask);
    sa
  };
  let result = unsafe {
    libc::sigaction(libc::SIGWINCH, &sa, std::ptr::null_mut())
  };
  if result == -1 {
    return Err(io::Error::last_os_error());
  }
  Ok(())
}

fn uninstall_resize_handler() -> LibcResult<()> {
  let sa = unsafe {
    let mut sa: libc::sigaction = std::mem::zeroed();
    sa.sa_sigaction = libc::SIG_DFL;
    sa
  };
  let result = unsafe {
    libc::sigaction(libc::SIGWINCH, &sa, std::ptr::null_mut())
  };
  if result == -1 {
    return Err(io::Error::last_os_error());
  }
  Ok(())
}
