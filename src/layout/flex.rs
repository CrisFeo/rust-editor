use crate::*;

pub enum Direction {
  Horizontal,
  Vertical,
}

pub struct Flex<C> {
  pub geo: Geometry,
  pub offsets: Vec<usize>,
  pub direction: Direction,
  pub children: C,
}

pub fn row<C>(children: C) -> Flex<C> {
  Flex {
    geo: Default::default(),
    offsets: vec![],
    direction: Direction::Horizontal,
    children,
  }
}

pub fn column<C>(children: C) -> Flex<C> {
  Flex {
    geo: Default::default(),
    offsets: vec![],
    direction: Direction::Vertical,
    children,
  }
}

type Children = Vec<Box<dyn Component>>;

impl Component for Flex<Children> {
  fn layout(&mut self, c: Constraints) -> Geometry {
    // TODO layout flexible items last
    self.offsets.clear();
    let mut cross_size = 0;
    let mut main_size = 0;
    for child in self.children.iter_mut() {
      let c = match self.direction {
        Direction::Horizontal => Constraints {
          min_width: 0,
          max_width: c.max_width - main_size,
          min_height: c.min_height,
          max_height: c.max_height,
        },
        Direction::Vertical => Constraints {
          min_width: c.min_width,
          max_width: c.max_width,
          min_height: 0,
          max_height: c.max_height - main_size,
        },
      };
      let child_geo = child.layout(c);
      let (child_main, child_cross) = match self.direction {
        Direction::Horizontal => {
          (child_geo.width, child_geo.height)
        }
        Direction::Vertical => {
          (child_geo.height, child_geo.width)
        }
      };
      self.offsets.push(main_size);
      cross_size = cross_size.max(child_cross);
      main_size += child_main;
    }
    self.geo = match self.direction {
      Direction::Horizontal => Geometry {
        width: main_size.max(c.min_width),
        height: cross_size.max(c.min_height),
      },
      Direction::Vertical => Geometry {
        width: cross_size.max(c.min_width),
        height: main_size.max(c.min_height),
      },
    };
    self.geo
  }

  fn draw(&self, c: DrawContext, x: usize, y: usize) {
    let pairs = self.children.iter().zip(self.offsets.iter());
    for (child, offset) in pairs {
      let c = DrawContext {
        terminal: c.terminal,
        bg: c.bg,
        fg: c.fg,
      };
      child.draw(c, x, y + offset);
    }
  }
}
