use rust_editor::*;
use std::panic::{catch_unwind, resume_unwind};
use std::process::exit;

fn main() {
  let result = catch_unwind(|| {
    let filename = std::env::args().nth(1);
    let theme = load_theme();
    let mut bus = Bus::default();
    let ipc = Ipc::new(bus.split());
    let mut ui = Ui::create(bus.split(), theme);
    let mut views = Views::default();
    let mut registry = Registry::default();
    let mut toast = Toast::default();
    views
      .add(load_buffer(filename), Window::new(ui.buffer_size()));
    'main_loop: loop {
      ui.render(&toast, views.current());
      let event = bus.poll();
      let Some(event) = event else {
        break;
      };
      match event {
        BusEvent::Keys(keys) => {
          for key in keys {
            let should_quit = update_application(
              bus.split(),
              &ipc,
              &ui,
              &mut toast,
              &mut views,
              &mut registry,
              key,
            );
            if should_quit {
              break 'main_loop;
            }
          }
        }
        BusEvent::Redraw => {
          views.current().window.set_size(ui.buffer_size());
        }
        BusEvent::Suspend => {
          ui.suspend();
          bus.split().send(BusEvent::Redraw).expect(
            "should be able to send a redraw after resume",
          );
        }
      }
      enforce_cursor_visibility(views.current());
    }
  });
  if let Err(e) = result {
    resume_unwind(e);
  }
}

fn load_buffer(filename: Option<String>) -> Buffer {
  let buffer = match filename {
    Some(filename) => Buffer::new_from_file(filename),
    None => Ok(Buffer::new_scratch()),
  };
  match buffer {
    Ok(buffer) => buffer,
    Err(e) => {
      eprintln!("{e}");
      exit(1);
    }
  }
}

fn load_theme() -> Theme {
  let mut ramp = [
    Some(Color::Black),
    Some(Color::DarkGrey),
    Some(Color::Grey),
    Some(Color::White),
  ];
  if option_env!("THEME") == Some("light") {
    ramp.reverse();
  }
  Theme {
    default_face: (None, None),
    selection_primary_face: (ramp[1], ramp[0]),
    selection_secondary_face: (ramp[1], ramp[0]),
    cursor_primary_face: (ramp[3], ramp[0]),
    cursor_secondary_face: (ramp[2], ramp[0]),
    status_face: (ramp[0], ramp[3]),
    new_line_char: '¬',
    end_of_file_char: 'Ω',
  }
}

fn update_application(
  bus: BusSender,
  ipc: &Ipc,
  ui: &Ui,
  toast: &mut Toast,
  views: &mut Views,
  registry: &mut Registry,
  key: Key,
) -> bool {
  toast.status = None;
  let view = views.current();
  let commands = view.mode.update(
    ModeContext {
      ipc,
      toast,
      buffer: &mut view.buffer,
      window: &mut view.window,
      registry,
    },
    key,
  );
  for command in commands {
    match command {
      UpdateCommand::SwitchMode(next_mode) => {
        let view = views.current();
        view.mode = next_mode;
      }
      UpdateCommand::SendKeys(keys) => bus
        .send(BusEvent::Keys(keys))
        .expect("unable to send keys to bus"),
      UpdateCommand::ViewPrev => views.prev(),
      UpdateCommand::ViewNext => views.next(),
      UpdateCommand::Open(filename) => {
        if filename.is_empty() {
          if views.current().buffer.reload_from_file().is_err() {
            toast.status = Some("could not write file".into());
          }
        } else {
          let found = views.find(&filename);
          let index = match found {
            Some(index) => index,
            None => views.add(
              load_buffer(Some(filename)),
              Window::new(ui.buffer_size()),
            ),
          };
          views.goto(index);
        }
      }
      UpdateCommand::Close => {
        if views.count() == 1 {
          return true;
        }
        views.del(views.current_index());
      }
      UpdateCommand::Quit => return true,
    }
  }
  false
}

fn enforce_cursor_visibility(view: &mut View) {
  if view.window.keep_cursor_visible {
    let target_cursor = view
      .mode
      .preview_selections()
      .and_then(|ps| ps.first())
      .unwrap_or(view.buffer.primary_selection())
      .cursor();
    view
      .window
      .scroll_into_view(&view.buffer.contents, target_cursor);
  }
  view.window.keep_cursor_visible = true;
}
