//! Card: a panel that groups what belongs together on a screen.

use gpui::{
  AnyElement, App, IntoElement, RenderOnce, SharedString, StyleRefinement, Window, div, prelude::*,
};

use crate::components::text::{call_site_id, readable_heading, unique_id};
use crate::macros::apply_style;
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// A panel on the surface color with a quiet edge, its children in a column with room between
/// them, under an optional title.
#[derive(IntoElement)]
pub struct Card {
  id: gpui::ElementId,
  title: Option<SharedString>,
  padding: Space,
  style: StyleRefinement,
  children: Vec<AnyElement>,
}

container!(Card);

#[track_caller]
pub fn card() -> Card {
  Card {
    id: call_site_id(&SharedString::default()),
    title: None,
    padding: Space::Large100,
    style: StyleRefinement::default(),
    children: Vec::new(),
  }
}

impl Card {
  pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    self.title = Some(title.into());
    self
  }

  /// The room inside the edge, [`Space::Large100`] unless set.
  pub fn padding(mut self, padding: Space) -> Self {
    self.padding = padding;
    self
  }
}

impl RenderOnce for Card {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let title = self.title.map(|title| {
      div()
        .text_size(TextSize::Large.px())
        .line_height(TextSize::Large.line_height())
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(palette.text)
        .child(readable_heading(unique_id(self.id, window, cx), title))
    });
    let element = div()
      .flex()
      .flex_col()
      .gap(Space::Base.px())
      .p(self.padding.px())
      .rounded(Radius::Large.px())
      .border_1()
      .border_color(palette.border)
      .bg(palette.surface);
    apply_style(element, &self.style)
      .children(title)
      .children(self.children)
  }
}
