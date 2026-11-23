use crate::*;

pub struct Fill<C> {
  pub geo: Geometry,
  pub ch: char,
  pub child: C,
}

pub fn fill<C>(
  ch: char,
  child: C,
) -> Fill<C> {
  Fill {
  	geo: Default::default(),
  	ch,
  	child,
  }
}

impl<C: Component> Component for Fill<C> {
  fn layout(&mut self, c: Constraints) -> Geometry {
    self.geo = self.child.layout(c);
    self.geo
  }

  fn draw(&self, mut c: DrawContext, x: usize, y: usize) {
    for c_y in 0..self.geo.height {
      for c_x in 0..self.geo.width {
        c.set_char(x + c_x, y + c_y, self.ch);
      }
    }
    self.child.draw(c, x, y);
  }
}
