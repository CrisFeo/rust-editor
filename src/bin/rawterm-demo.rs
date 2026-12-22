use rust_editor::*;
use std::panic::{catch_unwind, resume_unwind};
use std::thread::sleep;
use std::time::Duration;
use std::process::Command;
use std::io::Write;

fn main() {
  let result = catch_unwind(|| {
    let mut terminal = RawTerminal::create()
      .expect("should be able to create terminal");
    let mut buffer = String::new();
    while let Some(input) = terminal.poll() {
      let output = terminal.output();
      match input.as_ref() {
        "Q" => break,
        "\r" => {
          match buffer.as_str() {
            "quit" => break,
            "nap" => {
              terminal.suspend().unwrap();
              sleep(Duration::from_secs(3));
              terminal.resume().unwrap();
            },
            input => {
              let mut command = Command::new("sh");
              command.arg("-c");
              command.arg(input);
              terminal.suspend().unwrap();
              let child = command.spawn().unwrap();
              child.wait_with_output().unwrap();
              terminal.resume().unwrap();
            },
          }
          buffer.clear();
        }
        input => {
          write!(output, "{input}").unwrap();
          output.flush().unwrap();
          buffer.push_str(input);
        }
      }
    }
    println!("done!");
  });
  if let Err(e) = result {
    resume_unwind(e);
  }
}
