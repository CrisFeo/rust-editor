mod fill;
mod fixed;
mod flex;
mod style;
mod text;

pub use fill::*;
pub use fixed::*;
pub use flex::*;
pub use style::*;
pub use text::*;

use crate::*;
use std::ops::{Deref, DerefMut};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Constraints {
  pub min_width: usize,
  pub max_width: usize,
  pub min_height: usize,
  pub max_height: usize,
}

#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct Geometry {
  pub width: usize,
  pub height: usize,
}

pub trait Component {
  fn layout(&mut self, c: Constraints) -> Geometry;
  fn draw(&self, c: DrawContext, x: usize, y: usize);
}

impl<C: Component> Component for Box<C> {
  fn layout(&mut self, c: Constraints) -> Geometry {
    self.deref_mut().layout(c)
  }

  fn draw(&self, c: DrawContext, x: usize, y: usize) {
    self.deref().draw(c, x, y)
  }
}

impl Component for Box<dyn Component> {
  fn layout(&mut self, c: Constraints) -> Geometry {
    self.deref_mut().layout(c)
  }

  fn draw(&self, c: DrawContext, x: usize, y: usize) {
    self.deref().draw(c, x, y)
  }
}

pub trait IntoComponents {
  fn into() -> Vec<Box<dyn Component>>;
}

pub struct DrawContext<'a> {
  pub terminal: &'a mut Terminal,
  pub fg: Option<Color>,
  pub bg: Option<Color>,
}

impl<'a> DrawContext<'a> {
  fn set_char(&mut self, x: usize, y: usize, ch: char) {
    self.terminal.draw(y, x, ch, self.bg, self.fg);
  }
}
