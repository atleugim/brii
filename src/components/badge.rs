//! Badge: a short label that gives something a status or a category.

use gpui::{
  App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::text::{call_site_id, readable};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize, Tone};

/// A short label in a pill, colored by its [`Tone`]. A strong badge is filled with the tone, for
/// the one that must catch the eye.
#[derive(IntoElement)]
pub struct Badge {
  id: ElementId,
  label: SharedString,
  tone: Tone,
  strong: bool,
}

#[track_caller]
pub fn badge(label: impl Into<SharedString>) -> Badge {
  let label = label.into();
  Badge {
    id: call_site_id(&label),
    label,
    tone: Tone::Neutral,
    strong: false,
  }
}

impl Badge {
  /// Names the badge for assistive technology. Equal badges made at one place are told apart
  /// already; an id of its own keeps a badge's name when the ones before it come and go.
  pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    self.id = id.into();
    self
  }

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
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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
      .child(readable(self.id, self.label, window, cx))
  }
}
