//! Tooltip: a short hint that shows while the pointer rests on something.

use gpui::{
  AnyView, App, Context, IntoElement, Render, Role, SharedString, Window, div, prelude::*,
};
use gpui_base::TestSupportExt as _;

use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// What a tooltip says. Any element with an id takes one through GPUI's `tooltip`, and a brii
/// [`crate::Button`] through its own:
///
/// ```ignore
/// Button::new("save", "Save").tooltip(Tooltip::text("Save the file").shortcut(["⌘", "S"]))
/// div().id("close").tooltip(tooltip("Close"))
/// ```
#[derive(Clone)]
pub struct Tooltip {
  text: SharedString,
  shortcut: Vec<SharedString>,
}

impl Tooltip {
  pub fn text(text: impl Into<SharedString>) -> Self {
    Self {
      text: text.into(),
      shortcut: Vec::new(),
    }
  }

  /// The shortcut that does the same, shown after the text.
  pub fn shortcut<K: Into<SharedString>>(mut self, keys: impl IntoIterator<Item = K>) -> Self {
    self.shortcut = keys.into_iter().map(Into::into).collect();
    self
  }

  /// What GPUI's `tooltip` takes: it calls this every time it shows the tooltip.
  pub fn build(self) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| {
      let tooltip = self.clone();
      cx.new(|_| TooltipView(tooltip)).into()
    }
  }
}

/// A tooltip that only says `text`, for GPUI's `tooltip`.
pub fn tooltip(
  text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
  Tooltip::text(text).build()
}

struct TooltipView(Tooltip);

impl Render for TooltipView {
  fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let tooltip = &self.0;
    // Observed so UI tests can find it; outside tests this is a plain wrapper.
    div()
      .id("brii-tooltip")
      .test_support()
      .p(Space::Small400.px())
      .child(
        gpui_base::Tooltip::new("brii-tooltip-popup")
          .flex()
          .items_center()
          .gap(Space::Small200.px())
          .px(Space::Small200.px())
          .py(Space::Small400.px())
          .rounded(Radius::Base.px())
          .bg(palette.text)
          .text_color(palette.background)
          .text_size(TextSize::Small.px())
          .line_height(TextSize::Small.line_height())
          .child(readable_once("text", tooltip.text.clone()))
          .when(!tooltip.shortcut.is_empty(), |this| {
            this.child(
              div()
                .id("shortcut")
                .role(Role::Label)
                .aria_label(tooltip.shortcut.join(" "))
                .text_color(palette.background.opacity(0.65))
                .child(SharedString::from(tooltip.shortcut.join(""))),
            )
          }),
      )
  }
}
