//! Frame: the generic container, with padding, a background, an edge and rounded corners.

use gpui::{AnyElement, App, IntoElement, RenderOnce, StyleRefinement, Window, div, prelude::*};

use crate::macros::apply_style;
use crate::theme::Theme;
use crate::tokens::{Radius, Space};

/// What fills a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Background {
  /// Nothing: what is behind shows through.
  #[default]
  Transparent,
  /// The window's own color.
  Base,
  /// A panel over the window, such as a card.
  Surface,
  /// Set back from what is around it, such as a well.
  Sunken,
}

/// The edge of a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Border {
  #[default]
  None,
  /// The quiet edge of a card or a panel.
  Base,
  /// The edge of a control, which stands out more.
  Strong,
}

/// The generic container. Children are laid out in a column unless the caller styles it
/// otherwise; use a [`crate::Stack`] for gaps between them.
#[derive(IntoElement)]
pub struct Frame {
  padding_x: Space,
  padding_y: Space,
  background: Background,
  border: Border,
  radius: Radius,
  style: StyleRefinement,
  children: Vec<AnyElement>,
}

container!(Frame);

/// A [`Frame`] with no padding, background or edge.
pub fn frame() -> Frame {
  Frame {
    padding_x: Space::None,
    padding_y: Space::None,
    background: Background::Transparent,
    border: Border::None,
    radius: Radius::None,
    style: StyleRefinement::default(),
    children: Vec::new(),
  }
}

impl Frame {
  /// The same padding on every side.
  pub fn padding(self, space: Space) -> Self {
    self.padding_x(space).padding_y(space)
  }

  /// Padding on the left and right.
  pub fn padding_x(mut self, space: Space) -> Self {
    self.padding_x = space;
    self
  }

  /// Padding at the top and bottom.
  pub fn padding_y(mut self, space: Space) -> Self {
    self.padding_y = space;
    self
  }

  pub fn background(mut self, background: Background) -> Self {
    self.background = background;
    self
  }

  pub fn border(mut self, border: Border) -> Self {
    self.border = border;
    self
  }

  pub fn radius(mut self, radius: Radius) -> Self {
    self.radius = radius;
    self
  }
}

impl RenderOnce for Frame {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = Theme::palette(cx);
    let background = match self.background {
      Background::Transparent => None,
      Background::Base => Some(palette.background),
      Background::Surface => Some(palette.surface),
      Background::Sunken => Some(palette.surface_sunken),
    };
    let border = match self.border {
      Border::None => None,
      Border::Base => Some(palette.border),
      Border::Strong => Some(palette.border_strong),
    };
    let element = div()
      .flex()
      .flex_col()
      .px(self.padding_x.px())
      .py(self.padding_y.px())
      .rounded(self.radius.px())
      .when_some(background, |this, color| this.bg(color))
      .when_some(border, |this, color| this.border_1().border_color(color));
    apply_style(element, &self.style).children(self.children)
  }
}
