use crate::*;

pub struct Fixed<C> {
  pub width: Option<usize>,
  pub height: Option<usize>,
  pub child: Option<C>,
}

pub fn fixed<C>(
  width: Option<usize>,
  height: Option<usize>,
  child: Option<C>,
) -> Fixed<C> {
  Fixed {
    width,
    height,
    child,
  }
}

impl<C: Component> Component for Fixed<C> {
  fn layout(&mut self, c: Constraints) -> Geometry {
    let width =
      c.min_width.max(c.max_width.min(self.width.unwrap_or(0)));
    let height = c
      .min_height
      .max(c.max_height.min(self.height.unwrap_or(0)));
    if let Some(child) = &mut self.child {
      child.layout(Constraints {
        min_width: width,
        max_width: width,
        min_height: height,
        max_height: height,
      });
    }
    Geometry { width, height }
  }

  fn draw(&self, c: DrawContext, x: usize, y: usize) {
    if let Some(child) = &self.child {
      child.draw(c, x, y);
    }
  }
}
