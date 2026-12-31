//! InlineError: says what is wrong next to the thing it is about.

use gpui::{App, ElementId, IntoElement, RenderOnce, Role, SharedString, Window, div, prelude::*};
use gpui_base::TestSupportExt as _;

use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Space, TextSize};

/// An alert icon and a message in the critical color, announced to assistive technology at once.
/// [`crate::TextField::error`] has one built in; this is for anything else, such as a group of
/// choices.
#[derive(IntoElement)]
pub struct InlineError {
  id: ElementId,
  message: SharedString,
}

impl InlineError {
  pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
    Self {
      id: id.into(),
      message: message.into(),
    }
  }
}

impl RenderOnce for InlineError {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let color = Theme::palette(cx).critical.text;
    div()
      .id(self.id)
      .test_support()
      .role(Role::Alert)
      .aria_label(self.message.clone())
      .flex()
      .items_center()
      .gap(Space::Small400.px())
      .text_size(TextSize::Small.px())
      .text_color(color)
      .child(
        icon(IconName::CircleAlert)
          .size(IconSize::Small)
          .color(color),
      )
      .child(readable_once("message", self.message))
  }
}
