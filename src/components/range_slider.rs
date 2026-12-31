//! RangeSlider: picks a low and a high number in a range, with a thumb for each.

use gpui::{
  AccessibleAction, App, Entity, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton,
  Orientation, RenderOnce, Role, SharedString, Window, div, prelude::*, px, relative,
};
use gpui_base::slider::{
  SliderEvent, SliderIndicator, SliderState, SliderThumb, SliderTrack, SliderValue,
};

use crate::components::checkbox::focus_visible;
use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::slider::{format_value, precision};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

const BAR_HEIGHT: f32 = 4.0;
const THUMB: f32 = 16.0;
const HIT_HEIGHT: f32 = 20.0;
/// How many steps PageUp and PageDown move a thumb.
const PAGE_STEPS: f32 = 10.0;

/// A slider with two thumbs, for a low and a high value, around a [`SliderState`] the caller
/// owns whose value is a range:
///
/// ```ignore
/// let price = cx.new(|_| SliderState::new().min(0.).max(500.).step(5.).default_value(50.0..200.0));
/// // In render:
/// RangeSlider::new(&price).label("Price")
/// ```
///
/// Each thumb takes focus on its own and moves with the arrow keys, PageUp and PageDown, Home
/// and End; neither passes the other. A press on the track moves the nearer thumb. Assistive
/// technology hears two sliders, "Price minimum" and "Price maximum".
#[derive(IntoElement)]
pub struct RangeSlider {
  state: Entity<SliderState>,
  label: Option<SharedString>,
  show_value: bool,
  disabled: bool,
}

impl RangeSlider {
  pub fn new(state: &Entity<SliderState>) -> Self {
    Self {
      state: state.clone(),
      label: None,
      show_value: false,
      disabled: false,
    }
  }

  /// What the slider sets, above it. Assistive technology names each thumb after it.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// Shows the low and the high value at the end of the label's line.
  pub fn show_value(mut self, show_value: bool) -> Self {
    self.show_value = show_value;
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

/// How far a key moves a thumb, toward the high end when positive.
fn key_delta(event: &KeyDownEvent, rtl: bool, step: f32, range: f32) -> Option<f32> {
  if event.keystroke.modifiers.modified() {
    return None;
  }
  // The track grows to the left in a right-to-left layout.
  let toward_end = if rtl { -step } else { step };
  match event.keystroke.key.as_str() {
    "right" => Some(toward_end),
    "left" => Some(-toward_end),
    "up" => Some(step),
    "down" => Some(-step),
    "pageup" => Some(step * PAGE_STEPS),
    "pagedown" => Some(-step * PAGE_STEPS),
    "home" => Some(-range),
    "end" => Some(range),
    _ => None,
  }
}

/// Where a thumb lands for a value asked for directly, on a slider over `min..=max`: on the step
/// grid counted from `min`, then between `lowest` and `highest`, the thumb's own bounds. It is
/// worked out from the value asked for alone, so where the thumb was does not change it. A value
/// at or past either end lands on that end, as End and Home do, even when the steps do not reach
/// it. Bounds the wrong way round, as after a new maximum below the range, or that are not
/// numbers, take no value.
fn landing(target: f32, lowest: f32, highest: f32, min: f32, max: f32, step: f32) -> Option<f32> {
  let ordered = |low: f32, high: f32| low.partial_cmp(&high).is_some_and(|order| order.is_le());
  if !ordered(lowest, highest) || !ordered(min, max) || !target.is_finite() {
    return None;
  }
  let target = if target >= max {
    max
  } else if target <= min {
    min
  } else if step > 0.0 && step.is_finite() {
    (min + ((target - min) / step).round() * step).min(max)
  } else {
    target
  };
  Some(target.clamp(lowest, highest))
}

/// The values one thumb can take: within the slider's ends and on its own side of the other
/// thumb, which may itself sit outside a minimum or maximum set since. The low thumb goes up to
/// the high value, the high one down to the low value. They can come out the wrong way round,
/// as when a new maximum falls below the low value.
fn thumb_bounds(start: bool, low: f32, high: f32, min: f32, max: f32) -> (f32, f32) {
  if start {
    (min, high.min(max))
  } else {
    (low.max(min), max)
  }
}

/// Sets one thumb to a value asked for directly, as assistive technology does. It reads the
/// value and bounds now, not at the last draw: an earlier request or a new minimum or maximum may
/// have moved things since. The value is set whole, not as a move from where the thumb was, which
/// would lose precision on the way.
pub(crate) fn set_thumb(
  state: &mut SliderState,
  start: bool,
  target: f32,
  window: &mut Window,
  cx: &mut gpui::Context<SliderState>,
) {
  let value = range_of(state);
  let (min, max, step) = (state.min_value(), state.max_value(), state.step_value());
  let now = if start { value.start() } else { value.end() };
  let (lowest, highest) = thumb_bounds(start, value.start(), value.end(), min, max);
  let Some(landing) = landing(target, lowest, highest, min, max, step) else {
    return;
  };
  if landing == now {
    return;
  }
  let range = if start {
    SliderValue::Range(landing, value.end())
  } else {
    SliderValue::Range(value.start(), landing)
  };
  state.set_value(range, window, cx);
  // As a key press does: a whole change at once.
  cx.emit(SliderEvent::Change(range));
  cx.emit(SliderEvent::Release(range));
}

/// The state's value as a range. A single value, which an app may set at any time, runs from the
/// minimum up to it.
fn range_of(state: &SliderState) -> SliderValue {
  let value = state.value();
  if value.is_range() {
    value
  } else {
    SliderValue::Range(state.min_value(), value.end())
  }
}

/// Moves one thumb by `delta` from where it is now, as a key or assistive technology asks, under
/// the same rules as a value set directly.
fn step_by(
  state: &mut SliderState,
  start: bool,
  delta: f32,
  window: &mut Window,
  cx: &mut gpui::Context<SliderState>,
) {
  let value = range_of(state);
  let now = if start { value.start() } else { value.end() };
  set_thumb(state, start, now + delta, window, cx);
}

impl RenderOnce for RangeSlider {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    // A single value becomes the range from the minimum up to it, so the two thumbs never drive
    // the same number.
    if !self.state.read(cx).value().is_range() {
      self.state.update(cx, |state, cx| {
        let range = range_of(state);
        state.set_value(range, window, cx);
      });
    }
    let state = self.state.read(cx);
    let fill = state.percentage();
    let value = state.value();
    let (low, high) = (value.start(), value.end());
    let (min, max) = (state.min_value(), state.max_value());
    let step = state.accessibility_step();
    let precision =
      precision(low, state.step_value(), min).max(precision(high, state.step_value(), min));
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    let disabled = self.disabled;
    let handles = window
      .use_keyed_state(
        ("brii-range-slider", self.state.entity_id()),
        cx,
        |_, cx| [cx.focus_handle(), cx.focus_handle()],
      )
      .read(cx)
      .clone();
    let label = self.label.clone().unwrap_or_else(|| "Range".into());

    // A press focuses the thumb it lands on. Where thumbs overlap every one under the pointer
    // hears it, in the order they are drawn, so the one on top, which also takes the drag, is
    // focused last and keeps it.
    let take_focus = |focus: &FocusHandle| {
      let focus = focus.clone();
      move |event: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
        if event.button == MouseButton::Left {
          window.focus(&focus, cx);
        }
      }
    };

    // The low thumb moves between the minimum and the high value, the high one between the low
    // value and the maximum.
    let thumb = |start: bool, focus: &FocusHandle, window: &mut Window| {
      let (at, now, name) = if start {
        (fill.start, low, "minimum")
      } else {
        (fill.end, high, "maximum")
      };
      // The bounds a move keeps to; when they cross, both name the one value left.
      let (lowest, highest) = thumb_bounds(start, low, high, min, max);
      let lowest = lowest.min(highest);
      let focused = focus_visible(focus, window);
      let nudge = |delta: f32| {
        let state = self.state.clone();
        move |_: Option<&gpui::accesskit::ActionData>, window: &mut Window, cx: &mut App| {
          state.update(cx, |state, cx| step_by(state, start, delta, window, cx));
        }
      };
      SliderThumb::new(&self.state)
        .start(start)
        .disabled(disabled)
        .when(!disabled || focus.is_focused(window), |this| {
          this.track_focus(&focus.clone().tab_stop(!disabled))
        })
        .role(Role::Slider)
        .aria_label(SharedString::from(format!("{label} {name}")))
        .aria_numeric_value(now as f64)
        .aria_min_numeric_value(lowest as f64)
        .aria_max_numeric_value(highest as f64)
        .aria_numeric_value_step(step as f64)
        .aria_orientation(Orientation::Horizontal)
        .when(!disabled, |this| {
          let state = self.state.clone();
          this
            .capture_any_mouse_down(take_focus(focus))
            .on_a11y_action(AccessibleAction::Increment, nudge(step))
            .on_a11y_action(AccessibleAction::Decrement, nudge(-step))
            .on_a11y_action(AccessibleAction::SetValue, {
              let state = self.state.clone();
              move |data, window, cx| {
                let Some(gpui::accesskit::ActionData::NumericValue(target)) = data else {
                  return;
                };
                let target = *target as f32;
                state.update(cx, |state, cx| set_thumb(state, start, target, window, cx));
              }
            })
            .on_key_down(move |event, window, cx| {
              let Some(delta) = key_delta(event, rtl, step, max - min) else {
                return;
              };
              cx.stop_propagation();
              state.update(cx, |state, cx| step_by(state, start, delta, window, cx));
            })
        })
        .absolute()
        .top(px((BAR_HEIGHT - THUMB) / 2.0))
        .map(|this| {
          if rtl {
            this.right(relative(at)).mr(px(-THUMB / 2.0))
          } else {
            this.left(relative(at)).ml(px(-THUMB / 2.0))
          }
        })
        .size(px(THUMB))
        .rounded(Radius::Full.px())
        .bg(gpui::white())
        .border_2()
        .border_color(palette.brand)
        .when(focused, |this| {
          this.shadow(vec![focus_ring(palette.focus_ring)])
        })
    };
    let low_thumb = thumb(true, &handles[0], window);
    let high_thumb = thumb(false, &handles[1], window);
    // With both thumbs at the maximum only the low one can move, but the high one is drawn on top
    // and would take the press. A bare stand-in for the low thumb goes over both: it starts the
    // low thumb's drag and focuses it. It has no focus of its own and no role, so the tab order
    // and what assistive technology hears stay as they are.
    let stacked = (!disabled && fill.start >= fill.end && fill.end >= 1.0).then(|| {
      div().id("brii-range-stacked").absolute().inset_0().child(
        SliderThumb::new(&self.state)
          .start(true)
          .capture_any_mouse_down(take_focus(&handles[0]))
          .absolute()
          .top(px((BAR_HEIGHT - THUMB) / 2.0))
          .map(|this| {
            if rtl {
              this.right(relative(1.0)).mr(px(-THUMB / 2.0))
            } else {
              this.left(relative(1.0)).ml(px(-THUMB / 2.0))
            }
          })
          .size(px(THUMB)),
      )
    });

    let release = |state: &Entity<SliderState>| {
      let state = state.clone();
      move |_: &gpui::MouseUpEvent, _: &mut Window, cx: &mut App| {
        state.update(cx, |state, cx| state.handle_release(cx))
      }
    };
    let slider = div()
      .id(("brii-range-slider", self.state.entity_id()))
      .flex()
      .w_full()
      .when(disabled, |this| this.opacity(DISABLED_OPACITY))
      .when(!disabled, |this| {
        this
          .on_mouse_up(MouseButton::Left, release(&self.state))
          .on_mouse_up_out(MouseButton::Left, release(&self.state))
      })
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
                  .map(|this| {
                    if rtl {
                      this.right(relative(fill.start))
                    } else {
                      this.left(relative(fill.start))
                    }
                  })
                  .h_full()
                  .w(relative(fill.end - fill.start))
                  .rounded(Radius::Full.px())
                  .bg(palette.brand),
              )
              .child(low_thumb)
              .child(high_thumb)
              .children(stacked),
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
              .child(SharedString::from(format!(
                "{} – {}",
                format_value(low, precision),
                format_value(high, precision)
              ))),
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

#[cfg(test)]
mod tests {
  use gpui::{AppContext as _, Empty, TestAppContext};
  use gpui_base::slider::SliderState;

  use super::{landing, set_thumb, step_by, thumb_bounds};

  #[gpui::test]
  fn a_step_on_a_single_value_set_since_the_last_draw_still_moves(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| Empty);
    let state = cx.new(|_| SliderState::new().min(0.0).max(100.0).step(1.0));
    let read = |cx: &mut TestAppContext| {
      cx.read(|cx| {
        let value = state.read(cx).value();
        (value.start(), value.end())
      })
    };
    window
      .update(cx, |_, window, cx| {
        state.update(cx, |state, cx| {
          state.set_value(40.0, window, cx);
          step_by(state, true, 1.0, window, cx);
        })
      })
      .unwrap();
    assert_eq!(
      read(cx),
      (1.0, 40.0),
      "the low thumb starts from the minimum"
    );
    window
      .update(cx, |_, window, cx| {
        state.update(cx, |state, cx| {
          state.set_value(40.0, window, cx);
          set_thumb(state, false, 50.0, window, cx);
        })
      })
      .unwrap();
    assert_eq!(read(cx), (0.0, 50.0));
  }

  #[test]
  fn a_thumb_keeps_within_the_ends_and_its_side_of_the_other() {
    assert_eq!(thumb_bounds(true, 20.0, 80.0, 0.0, 100.0), (0.0, 80.0));
    assert_eq!(thumb_bounds(false, 20.0, 80.0, 0.0, 100.0), (20.0, 100.0));
    // A new maximum of 40 under 20..80, and a new minimum of 50.
    assert_eq!(thumb_bounds(true, 20.0, 80.0, 0.0, 40.0), (0.0, 40.0));
    assert_eq!(thumb_bounds(false, 20.0, 80.0, 50.0, 100.0), (50.0, 100.0));
  }

  /// Where a thumb lands on whole steps from 0.
  fn whole(target: f32, lowest: f32, highest: f32) -> Option<f32> {
    landing(target, lowest, highest, 0.0, 100.0, 1.0)
  }

  #[test]
  fn a_thumb_lands_on_a_step_within_its_bounds() {
    assert_eq!(whole(30.4, 0.0, 80.0), Some(30.0));
    assert_eq!(
      whole(95.0, 0.0, 80.0),
      Some(80.0),
      "it stops at the other thumb"
    );
    assert_eq!(whole(-5.0, 0.0, 80.0), Some(0.0), "and at the minimum");
  }

  #[test]
  fn bounds_the_wrong_way_round_or_not_numbers_take_no_value() {
    assert_eq!(
      whole(45.0, 50.0, 40.0),
      None,
      "a maximum set below the range"
    );
    assert_eq!(whole(45.0, f32::NAN, 80.0), None);
    assert_eq!(whole(f32::NAN, 0.0, 80.0), None);
  }

  #[test]
  fn a_value_at_an_end_lands_there_off_the_steps() {
    // Steps of 4 from 0 reach 8, not the maximum 9.
    assert_eq!(landing(9.0, 4.0, 9.0, 0.0, 9.0, 4.0), Some(9.0));
    assert_eq!(landing(12.0, 4.0, 9.0, 0.0, 9.0, 4.0), Some(9.0));
    assert_eq!(
      landing(8.9, 4.0, 9.0, 0.0, 9.0, 4.0),
      Some(8.0),
      "short of the end, a step"
    );
  }

  /// A slider over `min..max` holding `range`, after `change` runs on it.
  fn after(
    cx: &mut TestAppContext,
    (min, max, step): (f32, f32, f32),
    range: std::ops::Range<f32>,
    change: impl FnOnce(&mut SliderState, &mut gpui::Window, &mut gpui::Context<SliderState>),
  ) -> (f32, f32) {
    let window = cx.add_window(|_, _| Empty);
    let state = cx.new(|_| {
      SliderState::new()
        .min(min)
        .max(max)
        .step(step)
        .default_value(range)
    });
    window
      .update(cx, |_, window, cx| {
        state.update(cx, |state, cx| change(state, window, cx))
      })
      .unwrap();
    let value = cx.read(|cx| state.read(cx).value());
    (value.start(), value.end())
  }

  #[gpui::test]
  fn a_set_value_reaches_an_end_the_steps_miss(cx: &mut TestAppContext) {
    let range = after(cx, (0.0, 9.0, 4.0), 0.0..4.0, |state, window, cx| {
      set_thumb(state, false, 9.0, window, cx)
    });
    assert_eq!(range, (0.0, 9.0));
  }

  #[gpui::test]
  fn a_set_value_keeps_a_thumb_within_new_ends(cx: &mut TestAppContext) {
    let low = after(cx, (0.0, 100.0, 1.0), 20.0..80.0, |state, window, cx| {
      state.set_max(40.0, window, cx);
      set_thumb(state, true, 60.0, window, cx)
    });
    assert_eq!(low, (40.0, 80.0), "the low thumb stops at the new maximum");
    let high = after(cx, (0.0, 100.0, 1.0), 20.0..80.0, |state, window, cx| {
      state.set_min(50.0, window, cx);
      set_thumb(state, false, 30.0, window, cx)
    });
    assert_eq!(
      high,
      (20.0, 50.0),
      "the high thumb stops at the new minimum"
    );
  }

  /// The low thumb's value after it is set to `target` from `from`, on a slider over `0..100`.
  fn set_low(cx: &mut TestAppContext, step: f32, from: f32, target: f32) -> f32 {
    let window = cx.add_window(|_, _| Empty);
    let state = cx.new(|_| {
      SliderState::new()
        .min(0.0)
        .max(100.0)
        .step(step)
        .default_value(from..90.0)
    });
    window
      .update(cx, |_, window, cx| {
        state.update(cx, |state, cx| set_thumb(state, true, target, window, cx))
      })
      .unwrap();
    cx.read(|cx| state.read(cx).value().start())
  }

  #[gpui::test]
  fn a_set_value_lands_on_the_same_step_from_any_start(cx: &mut TestAppContext) {
    for (step, target, far, near) in [
      (0.01, 0.015, 80.0, 0.01),
      (0.000001, 0.0000015, 80.0, 0.000001),
    ] {
      let from_far = set_low(cx, step, far, target);
      let from_near = set_low(cx, step, near, target);
      assert_eq!(
        from_far, from_near,
        "step {step}: {from_far} and {from_near}"
      );
      assert!(
        (from_far - target).abs() <= step,
        "step {step}: near the target: {from_far}"
      );
    }
  }

  #[gpui::test]
  fn a_set_value_on_bounds_the_wrong_way_round_changes_nothing(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| Empty);
    let state = cx.new(|_| {
      SliderState::new()
        .min(0.0)
        .max(500.0)
        .step(1.0)
        .default_value(50.0..200.0)
    });
    window
      .update(cx, |_, window, cx| {
        state.update(cx, |state, cx| {
          state.set_max(40.0, window, cx);
          set_thumb(state, false, 45.0, window, cx);
        })
      })
      .unwrap();
    let value = cx.read(|cx| state.read(cx).value());
    assert_eq!((value.start(), value.end()), (50.0, 200.0));
  }
}
