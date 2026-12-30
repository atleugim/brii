//! Kbd: a key, or a shortcut of several, as the person would press them.

use gpui::{
  App, ElementId, IntoElement, RenderOnce, Role, SharedString, Window, div, prelude::*, px,
};

use crate::components::text::{call_site_id, unique_id};

use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// A shortcut, one key per cap: `kbd(["⌘", "K"])`.
#[derive(IntoElement)]
pub struct Kbd {
  id: ElementId,
  keys: Vec<SharedString>,
}

/// Assistive technology reads the keys as one label, such as "⌘ K".
#[track_caller]
pub fn kbd<K: Into<SharedString>>(keys: impl IntoIterator<Item = K>) -> Kbd {
  let keys: Vec<SharedString> = keys.into_iter().map(Into::into).collect();
  Kbd {
    id: call_site_id(&keys.join(" ").into()),
    keys,
  }
}

impl Kbd {
  /// Names the shortcut for assistive technology. Equal shortcuts made at one place are told
  /// apart already; an id of its own keeps a shortcut's name when the ones before it come and go.
  pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    self.id = id.into();
    self
  }
}

impl RenderOnce for Kbd {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let label: SharedString = self.keys.join(" ").into();
    div()
      .id(unique_id(self.id, window, cx))
      .role(Role::Label)
      .aria_label(label)
      .flex()
      .items_center()
      .gap(Space::Small500.px())
      .children(self.keys.into_iter().map(move |key| {
        div()
          .flex()
          .items_center()
          .justify_center()
          .min_w(px(20.0))
          .h(px(20.0))
          .px(Space::Small400.px())
          .rounded(Radius::Small.px())
          .border_1()
          .border_b_2()
          .border_color(palette.border_strong)
          .bg(palette.surface)
          .text_size(TextSize::XSmall.px())
          .text_color(palette.text_secondary)
          .child(key)
      }))
  }
}
