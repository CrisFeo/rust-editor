use rust_editor::*;
use std::panic::{catch_unwind, resume_unwind};

fn main() {
  let result = catch_unwind(|| {
    let mut t = Terminal::create();
    let mut ui: Flex<Vec<Box<dyn Component>>> = column(vec![
      Box::new(
        style(
          Some(Some(Color::Red)),
          None,
          fill(
            '#',
            fixed(
              Some(5),
              Some(5),
              Some(text("wassup yall"))
            ),
          ),
        ),
      ),
      Box::new(text("hello world")),
    ]);
    /*
    style(
      Some(Some(Color::Red)),
      None,
      fill(
        '#',
        fixed(
          Some(5),
          Some(5),
          Some(
            style(
              None,
              Some(Some(Color::White)),
              text("Hello World!"),
            )
          ),
        ),
      )
    );
    */
    let (max_width, max_height) = t.size();
    ui.layout(Constraints {
      min_width: 0,
      max_width,
      min_height: 0,
      max_height,
    });
    let ctx = DrawContext {
			terminal: &mut t,
			fg: None,
			bg: None,
    };
    ui.draw(ctx, 0, 0);
    t.present();
    t.poll();
  });
  if let Err(e) = result {
    resume_unwind(e);
  }
}
