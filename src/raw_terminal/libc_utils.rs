use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

pub type LibcResult<T> = std::result::Result<T, io::Error>;

pub fn create_pipe(
  block: bool,
) -> io::Result<(OwnedFd, OwnedFd)> {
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

pub fn ping_fd(fd: RawFd) -> LibcResult<()> {
  let data = [1];
  let result =
    unsafe { libc::write(fd, data.as_ptr().cast(), data.len()) };
  if result < 0 {
    return Err(io::Error::last_os_error());
  }
  Ok(())
}

pub fn read_fd(
  fd: impl AsRawFd,
  buffer: &mut [u8],
) -> LibcResult<isize> {
  let result = unsafe {
    libc::read(
      fd.as_raw_fd(),
      buffer.as_mut_ptr() as *mut libc::c_void,
      buffer.len(),
    )
  };
  if result == -1 {
    return Err(io::Error::last_os_error());
  }
  Ok(result)
}
