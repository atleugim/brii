//! Skeleton: grey shapes where content will be, while it loads.

use std::time::Duration;

use gpui::{
  Animation, AnimationExt as _, App, ElementId, IntoElement, Pixels, RenderOnce, Role, Window, div,
  prelude::*, relative,
};
use gpui_base::TestSupportExt as _;

use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// Lines of placeholder text, or one block of a set height. It pulses unless the system asks for
/// less motion, and assistive technology hears it as "Loading".
#[derive(IntoElement)]
pub struct Skeleton {
  id: ElementId,
  lines: usize,
  height: Option<Pixels>,
}

impl Skeleton {
  /// One line of placeholder text.
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      lines: 1,
      height: None,
    }
  }

  /// How many lines of text it stands for. The last one is shorter, as a paragraph's is.
  pub fn lines(mut self, lines: usize) -> Self {
    self.lines = lines.max(1);
    self
  }

  /// A single block this tall in place of lines, for an image or a chart.
  pub fn height(mut self, height: impl Into<Pixels>) -> Self {
    self.height = Some(height.into());
    self
  }
}

impl RenderOnce for Skeleton {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let bar = |width: f32, height: Pixels| {
      div()
        .w(relative(width))
        .h(height)
        .rounded(Radius::Base.px())
        .bg(palette.surface_active)
    };
    let shapes: Vec<_> = match self.height {
      Some(height) => vec![bar(1.0, height)],
      None => (0..self.lines)
        .map(|line| {
          let last = line + 1 == self.lines && self.lines > 1;
          bar(if last { 0.6 } else { 1.0 }, TextSize::Base.px() * 0.75)
        })
        .collect(),
    };
    let element = div()
      .id(self.id.clone())
      .test_support()
      .role(Role::ProgressIndicator)
      .aria_label("Loading")
      .w_full()
      .flex()
      .flex_col()
      .gap(Space::Small200.px())
      .children(shapes);
    if cx.reduce_motion() {
      element.into_any_element()
    } else {
      element
        .with_animation(
          (self.id, "pulse"),
          Animation::new(Duration::from_millis(1600)).repeat(),
          |element, delta| {
            let wave = (delta * std::f32::consts::TAU).cos();
            element.opacity(0.75 + 0.25 * wave)
          },
        )
        .into_any_element()
    }
  }
}
