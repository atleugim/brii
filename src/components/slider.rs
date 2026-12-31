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
    let precision = precision(value, state.step_value(), state.min_value());
    // gpui-base maps the pointer and the arrow keys from the right in a right-to-left layout.
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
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
      .map(|this| {
        if rtl {
          this.right(relative(fill)).mr(px(-THUMB / 2.0))
        } else {
          this.left(relative(fill)).ml(px(-THUMB / 2.0))
        }
      })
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
                  .map(|this| if rtl { this.right_0() } else { this.left_0() })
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
              .child(SharedString::from(format_value(value, precision))),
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

/// How many decimals `value` needs. A value on the step grid, the minimum plus whole steps, needs
/// as many as the step and the minimum have, which also hides float noise; one off the grid, as a
/// value the app set or a maximum the steps do not reach, needs its own, up to six. A slider
/// without steps shows two.
pub(crate) fn precision(value: f32, step: f32, min: f32) -> usize {
  const MAX: usize = 6;
  let decimals = |number: f32| {
    let number = number.abs().to_string();
    number
      .split_once('.')
      .map_or(0, |(_, decimals)| decimals.len())
  };
  if !(step.is_finite() && step > 0.0) {
    return 2;
  }
  // Snapping adds float error that grows with the value, so the grid value is rebuilt and the
  // two compared within a few units of f32 precision at that size.
  let grid = min + ((value - min) / step).round() * step;
  let tolerance = 8.0 * f32::EPSILON * value.abs().max(grid.abs()).max(1.0);
  if (value - grid).abs() <= tolerance {
    decimals(step).max(decimals(min)).min(MAX)
  } else {
    decimals(value).min(MAX)
  }
}

/// A value as the slider shows it, to `precision` decimals without trailing zeros.
pub(crate) fn format_value(value: f32, precision: usize) -> String {
  let value = format!("{value:.precision$}");
  if value.contains('.') {
    value
      .trim_end_matches('0')
      .trim_end_matches('.')
      .to_string()
  } else {
    value
  }
}

#[cfg(test)]
mod tests {
  use super::{format_value, precision};

  fn shown(value: f32, step: f32, min: f32) -> String {
    format_value(value, precision(value, step, min))
  }

  #[test]
  fn whole_values_have_no_point_and_others_no_trailing_zeros() {
    assert_eq!(shown(40.0, 1.0, 0.0), "40");
    assert_eq!(shown(0.5, 0.1, 0.0), "0.5");
    assert_eq!(shown(0.25, 0.01, 0.0), "0.25");
    assert_eq!(shown(1.10, 0.01, 0.0), "1.1");
  }

  #[test]
  fn values_keep_the_decimals_their_step_and_minimum_need() {
    assert_eq!(shown(0.001, 0.001, 0.0), "0.001");
    assert_eq!(shown(0.002, 0.001, 0.0), "0.002");
    assert_eq!(shown(0.999, 0.001, 0.0), "0.999");
    assert_eq!(shown(0.015, 0.01, 0.005), "0.015");
    assert_eq!(shown(-2.5, 0.5, -10.0), "-2.5");
  }

  #[test]
  fn values_off_the_step_grid_keep_their_own_decimals() {
    assert_eq!(shown(0.25, 1.0, 0.0), "0.25", "a value the app set");
    assert_eq!(
      shown(1.25, 1.0, 0.0),
      "1.25",
      "a maximum the steps do not reach"
    );
    assert_eq!(
      shown(0.1 + 0.2, 0.1, 0.0),
      "0.3",
      "float noise on the grid is hidden"
    );
  }

  #[test]
  fn a_slider_without_steps_shows_two_decimals() {
    assert_eq!(shown(33.3333, 0.0, 0.0), "33.33");
  }
}
