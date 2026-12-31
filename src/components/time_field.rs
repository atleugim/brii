//! TimeField: a time of day the person types or steps, one part at a time.

use gpui::{
  App, ElementId, Entity, Focusable as _, FontWeight, IntoElement, RenderOnce, Role, SharedString,
  Window, div, prelude::*,
};
use gpui_base::{TestSupportExt as _, TimeFieldState};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{ControlSize, Radius, Space, TextSize};

/// A field showing a time as its parts, hour, minute and, when the state asks for them, second
/// and AM/PM, around a [`TimeFieldState`] the caller owns:
///
/// ```ignore
/// let start = cx.new(|cx| TimeFieldState::new(window, cx).hour_cycle(HourCycle::H12));
/// // In render:
/// TimeField::new("start", &start).label("Starts at")
/// ```
///
/// Tab reaches the hour, then moves part by part and leaves from the last one. Digits fill the
/// part in focus, Up and Down step it, Left and Right move between parts, and A or P sets the
/// half of the day. Subscribe to the state for `TimeFieldEvent::Change` to hear each change.
/// Assistive technology hears a time input named by the label, with the time as its value.
#[derive(IntoElement)]
pub struct TimeField {
  id: ElementId,
  state: Entity<TimeFieldState>,
  label: Option<SharedString>,
  details: Option<SharedString>,
  size: ControlSize,
  disabled: bool,
}

impl TimeField {
  pub fn new(id: impl Into<ElementId>, state: &Entity<TimeFieldState>) -> Self {
    Self {
      id: id.into(),
      state: state.clone(),
      label: None,
      details: None,
      size: ControlSize::Base,
      disabled: false,
    }
  }

  /// What the time is for, above the field. Assistive technology announces it too.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// A sentence under the field.
  pub fn details(mut self, details: impl Into<SharedString>) -> Self {
    self.details = Some(details.into());
    self
  }

  pub fn size(mut self, size: ControlSize) -> Self {
    self.size = size;
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

impl RenderOnce for TimeField {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let disabled = self.disabled;
    let focused = !disabled && self.state.read(cx).focus_handle(cx).is_focused(window);
    let border = if focused {
      palette.focus_ring
    } else {
      palette.border_strong
    };
    let size = self.size;

    let field = gpui_base::TimeField::new("field", &self.state)
      .disabled(disabled)
      .render_segment(move |segment, state, _, _| {
        segment
          .px(Space::Small500.px())
          .rounded(Radius::Small.px())
          .when(state.is_selected(), |this| this.bg(palette.selection))
          .into_any_element()
      })
      .flex()
      .items_center()
      .h(size.height())
      .px(size.padding_x())
      .gap(Space::Small500.px())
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

    let label = self.label.clone();
    div()
      .id(self.id)
      .test_support()
      // gpui-base's time input has no name of its own, so the group around it carries the label.
      .when_some(self.label, |this, label| {
        this.role(Role::Group).aria_label(label)
      })
      .flex()
      .flex_col()
      .items_start()
      .gap(Space::Small400.px())
      .when_some(label, |this, label| {
        this.child(
          div()
            .text_size(TextSize::Base.px())
            .line_height(TextSize::Base.line_height())
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.text)
            .child(label),
        )
      })
      .child(field)
      .when_some(self.details, |this, details| {
        this.child(
          div()
            .text_size(TextSize::Small.px())
            .line_height(TextSize::Small.line_height())
            .text_color(palette.text_secondary)
            .child(readable_once("details", details)),
        )
      })
  }
}
