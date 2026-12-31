//! Switch: turns a setting on or off at once, with its label beside it.

use std::rc::Rc;

use gpui::{
  App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::checkbox::focus_visible;
use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

const TRACK_WIDTH: f32 = 30.0;
const TRACK_HEIGHT: f32 = 18.0;
/// The gap between the track's edge and the thumb.
const INSET: f32 = 2.0;
const THUMB: f32 = TRACK_HEIGHT - 2.0 * INSET;

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A switch, for a setting that takes effect as soon as it changes. Its value is the caller's:
/// render the value [`Switch::on_change`] reports back through [`Switch::checked`].
#[derive(IntoElement)]
pub struct Switch {
  id: ElementId,
  label: Option<SharedString>,
  checked: bool,
  disabled: bool,
  on_change: Option<ChangeHandler>,
}

impl Switch {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      label: None,
      checked: false,
      disabled: false,
      on_change: None,
    }
  }

  /// What the switch turns on, beside it. Clicking it flips the switch too.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  pub fn checked(mut self, checked: bool) -> Self {
    self.checked = checked;
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Called with the value the switch should take.
  pub fn on_change(mut self, on_change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
    self.on_change = Some(Rc::new(on_change));
    self
  }
}

impl RenderOnce for Switch {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let focus_handle = window
      .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
      .read(cx)
      .clone();
    let focused = focus_visible(&focus_handle, window);
    let checked = self.checked;

    let track = div()
      .flex_none()
      .relative()
      .w(px(TRACK_WIDTH))
      .h(px(TRACK_HEIGHT))
      .rounded(Radius::Full.px())
      .bg(if checked {
        palette.brand
      } else {
        palette.border_strong
      })
      .when(focused, |this| {
        this.shadow(vec![focus_ring(palette.focus_ring)])
      })
      .child(
        div()
          .absolute()
          .top(px(INSET))
          .left(px(if checked {
            TRACK_WIDTH - THUMB - INSET
          } else {
            INSET
          }))
          .size(px(THUMB))
          .rounded(Radius::Full.px())
          .bg(gpui::white()),
      );

    gpui_base::Switch::new(self.id)
      .checked(checked)
      .disabled(self.disabled)
      .track_focus(&focus_handle)
      .when_some(self.label.clone(), |this, label| {
        this.accessibility_label(label)
      })
      .when_some(self.on_change, |this, on_change| {
        this.on_change(move |checked, _, window, cx| on_change(&checked, window, cx))
      })
      .flex()
      .items_center()
      .gap(Space::Small200.px())
      .cursor_pointer()
      .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY).cursor_default()))
      .child(track)
      .when_some(self.label, |this, label| {
        this.child(
          div()
            .text_size(TextSize::Base.px())
            .line_height(TextSize::Base.line_height())
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.text)
            .child(label),
        )
      })
  }
}
