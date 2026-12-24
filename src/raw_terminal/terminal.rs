use super::stdin_reader::*;
use std::error::Error;
use std::io::{self, BufWriter, Stdout, Write};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub enum RawEvent {
  Resize,
  Stdin(String),
}

pub struct RawTerminal {
  stdin_reader_thread: StdinReader,
  old_termios: libc::termios,
  output: BufWriter<Stdout>,
}

impl Drop for RawTerminal {
  fn drop(&mut self) {
    exit_alt_screen(&mut self.output)
      .expect("should exit alt screen on drop");
    exit_raw_mode(self.old_termios)
      .expect("should exit controlled terminal on drop");
  }
}

impl RawTerminal {
  pub fn create() -> Result<Self> {
    let mut output =
      BufWriter::with_capacity(1 << 14, io::stdout());
    let stdin_reader_thread = StdinReader::create()?;
    let old_termios = enter_raw_mode()?;
    enter_alt_screen(&mut output)?;
    Ok(Self {
      stdin_reader_thread,
      old_termios,
      output,
    })
  }

  pub fn suspend(&mut self) -> Result<()> {
    exit_alt_screen(&mut self.output)?;
    exit_raw_mode(self.old_termios)?;
    self.stdin_reader_thread.suspend()?;
    Ok(())
  }

  pub fn resume(&mut self) -> Result<()> {
    self.stdin_reader_thread.resume()?;
    self.old_termios = enter_raw_mode()?;
    enter_alt_screen(&mut self.output)?;
    Ok(())
  }

  pub fn poll(&mut self) -> Option<RawEvent> {
    self.stdin_reader_thread.poll()
  }

  pub fn output(&mut self) -> &mut BufWriter<Stdout> {
    &mut self.output
  }

  pub fn size(&self) -> Result<(usize, usize)> {
    let mut output =
      std::mem::MaybeUninit::<libc::winsize>::uninit();
    let result = unsafe {
      libc::ioctl(
        libc::STDOUT_FILENO,
        libc::TIOCGWINSZ,
        output.as_mut_ptr(),
      )
    };
    if result == -1 {
      return Err(io::Error::last_os_error().into());
    }
    let output = unsafe { output.assume_init() };
    Ok((output.ws_col.into(), output.ws_row.into()))
  }
}

fn enter_raw_mode() -> Result<libc::termios> {
  let mut old_termios = std::mem::MaybeUninit::uninit();
  let result = unsafe {
    libc::tcgetattr(libc::STDIN_FILENO, old_termios.as_mut_ptr())
  };
  if result != 0 {
    return Err(io::Error::last_os_error().into());
  }
  let old_termios = unsafe { old_termios.assume_init() };
  let mut raw_termios = old_termios;
  unsafe {
    libc::cfmakeraw(&mut raw_termios);
  }
  raw_termios.c_cc[libc::VMIN] = 1;
  raw_termios.c_cc[libc::VTIME] = 0;
  let result = unsafe {
    libc::tcsetattr(
      libc::STDIN_FILENO,
      libc::TCSAFLUSH,
      &raw_termios,
    )
  };
  if result != 0 {
    return Err(io::Error::last_os_error().into());
  }
  Ok(old_termios)
}

fn exit_raw_mode(old_termios: libc::termios) -> Result<()> {
  let result = unsafe {
    libc::tcsetattr(
      libc::STDIN_FILENO,
      libc::TCSAFLUSH,
      &old_termios,
    )
  };
  if result != 0 {
    return Err(io::Error::last_os_error().into());
  }
  Ok(())
}

fn enter_alt_screen(
  output: &mut BufWriter<Stdout>,
) -> Result<()> {
  write!(output, "\x1b[?1049h")?; // enter alt screen
  write!(output, "\x1b[?25l")?; // hide cursor
  write!(output, "\x1b[2J")?; // clear screen
  write!(output, "\x1b[1;1H")?; // move to top left
  output.flush()?;
  Ok(())
}

fn exit_alt_screen(
  output: &mut BufWriter<Stdout>,
) -> Result<()> {
  write!(output, "\x1b[?25h")?; // show cursor
  write!(output, "\x1b[?1049l")?; // exit alt screen
  output.flush()?;
  Ok(())
}
