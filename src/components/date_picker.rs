//! DatePicker: a field that opens a calendar to pick a day.

use gpui::{
  App, ElementId, Entity, FontWeight, IntoElement, RenderOnce, SharedString, Subscription, Window,
  anchored, deferred, div, prelude::*, px,
};
use gpui_base::TestSupportExt as _;
use gpui_base::{Calendar, CalendarEvent, CalendarItemKind, CalendarState};

use crate::components::focus::{DISABLED_OPACITY, PICKER_PANEL, TriggerArea, focus_ring};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{ControlSize, Radius, Space, TextSize};

const MONTHS: [&str; 12] = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// A field showing the picked day, which opens a month calendar under it. Arrow keys move
/// through the days and Enter picks one; picking closes the calendar, and so do Escape and a press
/// outside it. The day lives in a [`CalendarState`] the caller owns: subscribe to it for
/// `CalendarEvent::Selected` to hear the pick.
///
/// ```ignore
/// let ship_on = cx.new(|cx| CalendarState::new(window, cx));
/// // In render:
/// DatePicker::new("ship-on", &ship_on).label("Ship on")
/// ```
#[derive(IntoElement)]
pub struct DatePicker {
  id: ElementId,
  state: Entity<CalendarState>,
  label: Option<SharedString>,
  placeholder: SharedString,
  disabled: bool,
}

impl DatePicker {
  pub fn new(id: impl Into<ElementId>, state: &Entity<CalendarState>) -> Self {
    Self {
      id: id.into(),
      state: state.clone(),
      label: None,
      placeholder: "Pick a date".into(),
      disabled: false,
    }
  }

  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// What the field says while no day is picked, "Pick a date" unless set.
  pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
    self.placeholder = placeholder.into();
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

struct PickerState {
  focus: gpui::FocusHandle,
  open: bool,
  trigger: TriggerArea,
  _picks: Subscription,
}

/// The name of a month, from 1.
pub(crate) fn month_name(month: i32) -> &'static str {
  MONTHS[(month.clamp(1, 12) - 1) as usize]
}

impl RenderOnce for DatePicker {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let size = ControlSize::Base;
    let calendar = self.state;
    let date = calendar.read(cx).date();
    // Keyed by the calendar too, so a new calendar gets its own subscription.
    let key = (
      self.id.clone(),
      SharedString::from(format!("picker-{}", calendar.entity_id())),
    );
    let picker = window.use_keyed_state(key, cx, |window, cx| {
      // A pick closes the calendar and hands focus back to the field, the same day picked again
      // too; a date the app sets changes only what the field shows.
      let picks = cx.subscribe_in(
        &calendar,
        window,
        |picker: &mut PickerState, _, _: &CalendarEvent, window, cx| {
          if picker.open {
            picker.open = false;
            picker.focus.focus(window, cx);
            cx.notify();
          }
        },
      );
      PickerState {
        focus: cx.focus_handle(),
        open: false,
        trigger: TriggerArea::default(),
        _picks: picks,
      }
    });
    // Disabling closes the calendar for good, so enabling it again does not reopen it.
    if self.disabled && picker.read(cx).open {
      picker.update(cx, |picker, _| picker.open = false);
    }
    let (focus, open, trigger_area) = {
      let picker = picker.read(cx);
      (picker.focus.clone(), picker.open, picker.trigger.clone())
    };
    let set_open = {
      let (picker, calendar, focus) = (picker.clone(), calendar.clone(), focus.clone());
      move |open: bool, window: &mut Window, cx: &mut App| {
        picker.update(cx, |picker, cx| {
          picker.open = open;
          cx.notify();
        });
        let calendar_focus = calendar.read(cx).focus_handle.clone();
        let focus = focus.clone();
        window.defer(cx, move |window, cx| {
          if open {
            calendar_focus.focus(window, cx);
          } else if window.focused(cx).is_none() || calendar_focus.contains_focused(window, cx) {
            // Back to the field, unless the press that closed the calendar put focus elsewhere.
            focus.focus(window, cx);
          }
        });
      }
    };

    let shown: SharedString = date
      .format("%b %-d, %Y")
      .unwrap_or_else(|| self.placeholder.clone());
    let focused = focus.is_focused(window);
    let border = if focused {
      palette.focus_ring
    } else {
      palette.border_strong
    };
    let trigger = div()
      .id("trigger")
      .test_support()
      .flex()
      .items_center()
      .gap(Space::Small300.px())
      .h(size.height())
      .px(size.padding_x())
      .rounded(size.radius().px())
      .border_1()
      .border_color(border)
      .bg(palette.surface_input)
      .text_size(size.text().px())
      .text_color(if date.is_some() {
        palette.text
      } else {
        palette.text_secondary
      })
      .when(focused, |this| {
        this.shadow(vec![focus_ring(border.opacity(0.25))])
      })
      .when(!self.disabled, |this| {
        let set_open = set_open.clone();
        this
          .cursor_pointer()
          .on_click(move |_, window, cx| set_open(!open, window, cx))
      })
      .child(
        icon(IconName::Calendar)
          .size(IconSize::Small)
          .color(palette.text_secondary),
      )
      .child(div().flex_1().child(readable_once("value", shown.clone())));
    let trigger = trigger_area.around(trigger);

    let popup = open.then(|| {
      let close = set_open.clone();
      let item_palette = palette;
      deferred(
        anchored().snap_to_window().child(
          div()
            .id("calendar-panel")
            .test_support()
            .key_context(PICKER_PANEL)
            .occlude()
            .mt(Space::Small400.px())
            .p(Space::Base.px())
            .rounded(Radius::Large.px())
            .border_1()
            .border_color(palette.border)
            .bg(palette.surface)
            .text_color(palette.text)
            .text_size(TextSize::Small.px())
            .shadow(vec![gpui::BoxShadow {
              color: gpui::black().opacity(0.16),
              offset: gpui::point(px(0.0), px(6.0)),
              blur_radius: px(18.0),
              spread_radius: px(-4.0),
              inset: false,
            }])
            .on_mouse_down_out({
              let close = close.clone();
              move |event, window, cx| {
                if !trigger_area.contains(event.position) {
                  close(false, window, cx)
                }
              }
            })
            .on_key_down(move |event, window, cx| {
              if event.keystroke.key == "escape" {
                cx.stop_propagation();
                close(false, window, cx);
              }
            })
            .child(
              Calendar::new("calendar", &calendar)
                .label(|kind, value| match kind {
                  CalendarItemKind::Previous => "Previous month".into(),
                  CalendarItemKind::Next => "Next month".into(),
                  CalendarItemKind::Weekday => WEEKDAYS[value.rem_euclid(7) as usize].into(),
                  CalendarItemKind::MonthToggle | CalendarItemKind::Month => {
                    month_name(value).into()
                  }
                  _ => value.to_string().into(),
                })
                .item(move |item, state, _, _| {
                  let palette = item_palette;
                  let kind = state.kind();
                  let hover = palette.surface_hover;
                  let ring = palette.focus_ring;
                  let item = match kind {
                    CalendarItemKind::Previous | CalendarItemKind::Next => {
                      item.clear_children().child(
                        icon(if kind == CalendarItemKind::Previous {
                          IconName::ChevronLeft
                        } else {
                          IconName::ChevronRight
                        })
                        .size(IconSize::Small)
                        .color(palette.text),
                      )
                    }
                    _ => item,
                  };
                  let square = matches!(
                    kind,
                    CalendarItemKind::Day
                      | CalendarItemKind::Weekday
                      | CalendarItemKind::Previous
                      | CalendarItemKind::Next
                  );
                  item
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(square, |this| this.size(px(32.0)))
                    .when(!square, |this| this.h(px(32.0)).px(Space::Small200.px()))
                    .rounded(Radius::Base.px())
                    .when(kind == CalendarItemKind::Weekday, |this| {
                      this.text_color(palette.text_secondary)
                    })
                    .when(
                      matches!(
                        kind,
                        CalendarItemKind::MonthToggle | CalendarItemKind::YearToggle
                      ),
                      |this| this.font_weight(FontWeight::SEMIBOLD),
                    )
                    .when(state.is_muted() && kind == CalendarItemKind::Day, |this| {
                      this.text_color(palette.text_disabled)
                    })
                    .when(state.is_today() && !state.is_active(), |this| {
                      this.border_1().border_color(palette.border_strong)
                    })
                    .when(state.is_in_range(), |this| this.bg(palette.surface_active))
                    .when(state.is_active(), |this| {
                      this.bg(palette.brand).text_color(palette.on_brand)
                    })
                    .when(
                      state.is_disabled() && kind == CalendarItemKind::Day,
                      |this| this.opacity(DISABLED_OPACITY),
                    )
                    .when(
                      kind != CalendarItemKind::Weekday && !state.is_active(),
                      |this| this.hover(move |style| style.bg(hover)),
                    )
                    .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
                    .into_any_element()
                }),
            ),
        ),
      )
      .priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY))
    });

    let root = gpui_base::DatePicker::new(self.id, &focus)
      .open(open)
      .disabled(self.disabled)
      .on_open_change({
        let set_open = set_open.clone();
        move |open, window, cx| set_open(open, window, cx)
      })
      // gpui-base opens the picker on Enter only where a modal binds it; Enter, Space and Down
      // open it anywhere.
      .when(!open && !self.disabled, |this| {
        this.on_key_down(move |event, window, cx| {
          if matches!(event.keystroke.key.as_str(), "enter" | "space" | "down")
            && !event.keystroke.modifiers.modified()
          {
            cx.stop_propagation();
            set_open(true, window, cx);
          }
        })
      })
      .aria_label(
        self
          .label
          .clone()
          .unwrap_or_else(|| self.placeholder.clone()),
      )
      .aria_value(shown)
      .flex()
      .flex_col()
      .when(self.disabled, |this| this.opacity(DISABLED_OPACITY))
      .child(trigger)
      // At the bottom edge of the field, so the anchored panel opens under it.
      .child(div().relative().h_0().children(popup));

    div()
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
      .child(root)
  }
}
