//! Badge: a short label that gives something a status or a category.

use gpui::{App, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize, Tone};

/// A short label in a pill, colored by its [`Tone`]. A strong badge is filled with the tone, for
/// the one that must catch the eye.
#[derive(IntoElement)]
pub struct Badge {
  label: SharedString,
  tone: Tone,
  strong: bool,
}

pub fn badge(label: impl Into<SharedString>) -> Badge {
  Badge {
    label: label.into(),
    tone: Tone::Neutral,
    strong: false,
  }
}

impl Badge {
  pub fn tone(mut self, tone: Tone) -> Self {
    self.tone = tone;
    self
  }

  pub fn strong(mut self, strong: bool) -> Self {
    self.strong = strong;
    self
  }
}

impl RenderOnce for Badge {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let colors = Theme::palette(cx).tone(self.tone);
    let (background, text) = if self.strong {
      (colors.fill, colors.on_fill)
    } else {
      (colors.surface, colors.text)
    };
    div()
      .flex_none()
      .flex()
      .items_center()
      .h(px(20.0))
      .px(Space::Small300.px())
      .rounded(Radius::Full.px())
      .bg(background)
      .text_color(text)
      .text_size(TextSize::XSmall.px())
      .font_weight(FontWeight::MEDIUM)
      .child(self.label)
  }
}
