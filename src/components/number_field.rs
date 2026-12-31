//! NumberField: a field for a number, with buttons that step it up and down.

use gpui::{
  App, Entity, Focusable as _, FontWeight, IntoElement, RenderOnce, SharedString, Window, div,
  prelude::*, px,
};
use gpui_base::input::{Input, InputState};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{ControlSize, Radius, Space, TextSize};

/// A number field around an [`InputState`] the caller owns. Set the step and the range on the
/// state; the minus and plus buttons, Up and Down, and Page Up and Page Down step within it:
///
/// ```ignore
/// let quantity = cx.new(|cx| InputState::new(window, cx).step(1.0).min(1.0).max(99.0).default_value("1"));
/// // In render:
/// NumberField::new(&quantity).label("Quantity")
/// ```
#[derive(IntoElement)]
pub struct NumberField {
  state: Entity<InputState>,
  label: Option<SharedString>,
  disabled: bool,
}

impl NumberField {
  pub fn new(state: &Entity<InputState>) -> Self {
    Self {
      state: state.clone(),
      label: None,
      disabled: false,
    }
  }

  /// What the number is, above the field. Assistive technology announces it too.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

impl RenderOnce for NumberField {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let size = ControlSize::Base;
    let state = self.state;
    let disabled = self.disabled;
    let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
    let border = if focused {
      palette.focus_ring
    } else {
      palette.border_strong
    };
    state.update(cx, |state, cx| state.set_disabled(disabled, cx));
    let step = move |mark: IconName, label: &'static str| {
      let hover = palette.surface_hover;
      move |button: gpui_base::Button| {
        button
          .accessibility_label(label)
          .size(px(24.0))
          .flex()
          .items_center()
          .justify_center()
          .rounded(Radius::Small.px())
          .hover(move |style| style.bg(hover))
          .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY)))
          .child(
            icon(mark)
              .size(IconSize::Small)
              .color(palette.text_secondary),
          )
      }
    };
    let field = gpui_base::NumberInput::new(&state)
      .disabled(disabled)
      .when_some(self.label.clone(), |this, label| {
        this.accessibility_label(label)
      })
      .decrement_button(step(IconName::Minus, "Decrease value"))
      .increment_button(step(IconName::Plus, "Increase value"))
      .input(Input::new(&state))
      .flex()
      .items_center()
      .gap(Space::Small400.px())
      .h(size.height())
      .px(Space::Small400.px())
      .rounded(size.radius().px())
      .border_1()
      .border_color(border)
      .bg(palette.surface_input)
      .text_color(palette.text)
      .text_size(size.text().px())
      .when(focused, |this| {
        this.shadow(vec![focus_ring(border.opacity(0.25))])
      })
      .when(disabled, |this| this.opacity(DISABLED_OPACITY));
    div()
      .id(("brii-number-field", state.entity_id()))
      .flex()
      .flex_col()
      .gap(Space::Small400.px())
      .when_some(self.label, |this, label| {
        this.child(
          div()
            .text_size(TextSize::Base.px())
            .line_height(TextSize::Base.line_height())
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.text)
            .child(readable_once("label", label)),
        )
      })
      .child(field)
  }
}
