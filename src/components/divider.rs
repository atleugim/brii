//! Divider: a thin line between two parts of a screen.

use gpui::{App, IntoElement, RenderOnce, Window, div, prelude::*, px};

use crate::Direction;
use crate::theme::Theme;

/// A one-pixel line in the border color. A [`Direction::Inline`] divider runs top to bottom, to
/// split a row.
#[derive(IntoElement)]
pub struct Divider {
  direction: Direction,
}

/// A [`Divider`] that runs across, between blocks.
pub fn divider() -> Divider {
  Divider {
    direction: Direction::Block,
  }
}

impl Divider {
  pub fn direction(mut self, direction: Direction) -> Self {
    self.direction = direction;
    self
  }
}

impl RenderOnce for Divider {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let line = div().flex_none().bg(Theme::palette(cx).border);
    match self.direction {
      Direction::Block => line.w_full().h(px(1.0)),
      Direction::Inline => line.h_full().w(px(1.0)),
    }
  }
}
