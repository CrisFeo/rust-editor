use rust_editor::raw_terminal::*;
use std::io::Write;
use std::panic::{catch_unwind, resume_unwind};
use std::process::Command;
use std::sync::mpsc;
use std::thread::sleep;
use std::time::Duration;

fn main() {
  let result = catch_unwind(|| {
    let (tx, rx) = mpsc::channel();
    let mut terminal = RawTerminal::create(tx)
      .expect("should be able to create terminal");
    let mut buffer = String::new();
    while let Ok(event) = rx.recv() {
      match event {
        RawEvent::Resize => {
          let (w, h) = terminal.size().unwrap();
          let output = terminal.output();
          write!(output, "resized: {w},{h}\r\n").unwrap();
          output.flush().unwrap();
        }
        RawEvent::Stdin(input) => match input.as_ref() {
          "Q" => break,
          "\r" => {
            match buffer.as_str() {
              "quit" => break,
              "nap" => {
                terminal.suspend().unwrap();
                sleep(Duration::from_secs(3));
                terminal.resume().unwrap();
              }
              input => {
                let mut command = Command::new("sh");
                command.arg("-c");
                command.arg(input);
                terminal.suspend().unwrap();
                let child = command.spawn().unwrap();
                let result = child.wait_with_output().unwrap();
                terminal.resume().unwrap();
                let output = terminal.output();
                let status = result.status;
                writeln!(output, "status: {status}\r\n")
                  .unwrap();
                output.flush().unwrap();
              }
            }
            buffer.clear();
          }
          input => {
            let output = terminal.output();
            write!(output, "{input}").unwrap();
            output.flush().unwrap();
            buffer.push_str(input);
          }
        },
      }
    }
    println!("done!");
  });
  if let Err(e) = result {
    resume_unwind(e);
  }
}
