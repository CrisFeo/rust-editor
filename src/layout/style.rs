use crate::*;

pub struct Style<C> {
  pub bg: Option<Option<Color>>,
  pub fg: Option<Option<Color>>,
  pub child: C,
}

pub fn style<C>(
  bg: Option<Option<Color>>,
  fg: Option<Option<Color>>,
  child: C,
) -> Style<C> {
  Style {
  	bg,
  	fg,
  	child,
  }
}

impl<C: Component> Component for Style<C> {
  fn layout(&mut self, c: Constraints) -> Geometry {
    self.child.layout(c)
  }

  fn draw(&self, c: DrawContext, x: usize, y: usize) {
    let c = DrawContext {
      terminal: c.terminal,
      bg: self.bg.unwrap_or(c.bg),
      fg: self.fg.unwrap_or(c.fg),
    };
    self.child.draw(c, x, y);
  }
}
