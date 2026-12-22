use crate::*;

pub struct Text {
  pub geo: Geometry,
  pub value: String,
}

pub fn text(value: &str) -> Text {
  Text {
    geo: Default::default(),
    value: value.into(),
  }
}

impl Component for Text {
  fn layout(&mut self, c: Constraints) -> Geometry {
    let mut width = 0;
    let mut height = 0;
    let mut row_width = 0;
    for ch in self.value.chars() {
      match ch {
        '\n' => {
          width = width.max(row_width);
          row_width = 0;
          height += 1;
        }
        _ => {
          row_width += 1;
        }
      }
    }
    if row_width > 0 {
      width = width.max(row_width);
      height += 1;
    }
    self.geo = Geometry {
      width: c.min_width.max(c.max_width.min(width)),
      height: c.min_height.max(c.max_height.min(height)),
    };
    self.geo
  }

  fn draw(&self, mut c: DrawContext, x: usize, y: usize) {
    let mut c_x = 0;
    let mut c_y = 0;
    for ch in self.value.chars() {
      if ch == '\n' {
        c_x = 0;
        c_y += 1;
        continue;
      }
      if c_x < self.geo.width && c_y < self.geo.height {
        c.set_char(x + c_x, y + c_y, ch);
        c_x += 1;
      }
    }
  }
}
