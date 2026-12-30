//! Slider: picks a number in a range by dragging, clicking the track, or with the arrow keys.

use gpui::{
  App, Entity, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
  relative,
};
use gpui_base::slider::{SliderIndicator, SliderState, SliderThumb, SliderTrack};

use crate::components::checkbox::focus_visible;
use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// The height of the bar and the side of the thumb.
const BAR_HEIGHT: f32 = 4.0;
const THUMB: f32 = 16.0;
/// The height of the area that answers the pointer, taller than the bar so it is easy to hit.
const HIT_HEIGHT: f32 = 20.0;

/// A slider around a [`SliderState`] the caller owns, which holds the range, the step and the
/// value:
///
/// ```ignore
/// let volume = cx.new(|_| SliderState::new().min(0.).max(100.).step(1.).default_value(40.));
/// // In render:
/// Slider::new(&volume).label("Volume")
/// ```
///
/// Subscribe to the state for `SliderEvent::Change` while it moves, or `SliderEvent::Release`
/// once it settles.
#[derive(IntoElement)]
pub struct Slider {
  state: Entity<SliderState>,
  label: Option<SharedString>,
  show_value: bool,
  disabled: bool,
}

impl Slider {
  pub fn new(state: &Entity<SliderState>) -> Self {
    Self {
      state: state.clone(),
      label: None,
      show_value: false,
      disabled: false,
    }
  }

  /// What the slider sets, above it. Assistive technology announces it too.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// Shows the value at the end of the label's line.
  pub fn show_value(mut self, show_value: bool) -> Self {
    self.show_value = show_value;
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

impl RenderOnce for Slider {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let state = self.state.read(cx);
    let fill = state.percentage().end;
    let value = state.value().end();
    let disabled = self.disabled;
    let focus_handle = window
      .use_keyed_state(("brii-slider", self.state.entity_id()), cx, |_, cx| {
        cx.focus_handle()
      })
      .read(cx)
      .clone();
    let focused = focus_visible(&focus_handle, window);

    let thumb = SliderThumb::new(&self.state)
      .disabled(disabled)
      .absolute()
      .top(px((BAR_HEIGHT - THUMB) / 2.0))
      .left(relative(fill))
      .ml(px(-THUMB / 2.0))
      .size(px(THUMB))
      .rounded(Radius::Full.px())
      .bg(gpui::white())
      .border_2()
      .border_color(palette.brand)
      .when(focused, |this| {
        this.shadow(vec![focus_ring(palette.focus_ring)])
      });

    let slider = gpui_base::slider::Slider::new(&self.state)
      .disabled(disabled)
      .when(!disabled || focus_handle.is_focused(window), |this| {
        this.track_focus(&focus_handle.tab_stop(!disabled))
      })
      .when_some(self.label.clone(), |this, label| {
        this.accessibility_label(label)
      })
      .flex()
      .w_full()
      .when(disabled, |this| this.opacity(DISABLED_OPACITY))
      .child(
        SliderTrack::new(&self.state)
          .disabled(disabled)
          .flex()
          .items_center()
          .w_full()
          .h(px(HIT_HEIGHT))
          .when(!disabled, |this| this.cursor_pointer())
          .child(
            SliderIndicator::new(&self.state)
              .relative()
              .w_full()
              .h(px(BAR_HEIGHT))
              .rounded(Radius::Full.px())
              .bg(palette.border_strong)
              .child(
                div()
                  .absolute()
                  .top_0()
                  .left_0()
                  .h_full()
                  .w(relative(fill))
                  .rounded(Radius::Full.px())
                  .bg(palette.brand),
              )
              .child(thumb),
          ),
      );

    let header = (self.label.is_some() || self.show_value).then(|| {
      div()
        .flex()
        .items_center()
        .justify_between()
        .text_size(TextSize::Base.px())
        .line_height(TextSize::Base.line_height())
        .children(self.label.map(|label| {
          div()
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.text)
            .child(label)
        }))
        .when(self.show_value, |this| {
          this.child(
            div()
              .text_color(palette.text_secondary)
              .child(SharedString::from(format_value(value))),
          )
        })
    });

    div()
      .flex()
      .flex_col()
      .gap(Space::Small400.px())
      .children(header)
      .child(slider)
  }
}

/// A value as the slider shows it: whole numbers without a point.
fn format_value(value: f32) -> String {
  if value.fract() == 0.0 {
    format!("{value:.0}")
  } else {
    format!("{value:.2}")
      .trim_end_matches('0')
      .trim_end_matches('.')
      .to_string()
  }
}

#[cfg(test)]
mod tests {
  use super::format_value;

  #[test]
  fn whole_values_have_no_point_and_others_no_trailing_zeros() {
    assert_eq!(format_value(40.0), "40");
    assert_eq!(format_value(0.5), "0.5");
    assert_eq!(format_value(0.25), "0.25");
    assert_eq!(format_value(1.10), "1.1");
  }
}
