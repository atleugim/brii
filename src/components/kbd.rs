//! Kbd: a key, or a shortcut of several, as the person would press them.

use gpui::{App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// A shortcut, one key per cap: `kbd(["⌘", "K"])`.
#[derive(IntoElement)]
pub struct Kbd {
  keys: Vec<SharedString>,
}

pub fn kbd<K: Into<SharedString>>(keys: impl IntoIterator<Item = K>) -> Kbd {
  Kbd {
    keys: keys.into_iter().map(Into::into).collect(),
  }
}

impl RenderOnce for Kbd {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    div()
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
