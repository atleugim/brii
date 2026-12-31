//! ColorPicker: a button showing a color, which opens swatches and a hex field to change it.

use gpui::{
  App, ElementId, Entity, FontWeight, Hsla, IntoElement, RenderOnce, SharedString, Window,
  anchored, deferred, div, prelude::*, px,
};
use gpui_base::TestSupportExt as _;
use gpui_base::{ColorPickerState, ColorSwatch};

use crate::components::focus::{DISABLED_OPACITY, PICKER_PANEL, TriggerArea, focus_ring};
use crate::components::text::readable_once;
use crate::components::text_field::TextField;
use crate::theme::Theme;
use crate::tokens::{ControlSize, Radius, Space, TextSize};

struct PanelState {
  focus: gpui::FocusHandle,
  panel_focus: gpui::FocusHandle,
  was_open: bool,
  trigger: TriggerArea,
}

/// Whether two colors look the same, see-through ones included, to the nearest of 256 steps.
fn same_color(a: Hsla, b: Hsla) -> bool {
  let (a, b) = (a.to_rgb(), b.to_rgb());
  let step = |channel: f32| (channel * 255.0).round() as i32;
  [a.r, a.g, a.b, a.a].map(step) == [b.r, b.g, b.b, b.a].map(step)
}

/// A button with the color and its hex value, which opens a panel of swatches and a hex field.
/// Picking a swatch or typing a hex value changes the color; Escape and a press outside close the
/// panel. The color lives in a [`ColorPickerState`] the caller owns: subscribe to it for
/// `ColorPickerEvent::Change` to hear each change.
#[derive(IntoElement)]
pub struct ColorPicker {
  id: ElementId,
  state: Entity<ColorPickerState>,
  label: Option<SharedString>,
  swatches: Vec<Hsla>,
  disabled: bool,
}

impl ColorPicker {
  pub fn new(id: impl Into<ElementId>, state: &Entity<ColorPickerState>) -> Self {
    Self {
      id: id.into(),
      state: state.clone(),
      label: None,
      swatches: Vec::new(),
      disabled: false,
    }
  }

  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// The colors offered in the panel.
  pub fn swatches(mut self, swatches: impl IntoIterator<Item = Hsla>) -> Self {
    self.swatches.extend(swatches);
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

/// `color` as `#RRGGBB`.
/// Closes the panel without a pick: drops a color typed but not applied, and shows the applied
/// one in the hex field again, since `clear_preview` leaves alone text that never parsed, such
/// as "#12".
fn cancel(state: &Entity<ColorPickerState>, window: &mut Window, cx: &mut App) {
  state.update(cx, |state, cx| {
    state.clear_preview(window, cx);
    state.set_open(false, cx);
  });
  let (value, field) = {
    let state = state.read(cx);
    (state.value(), state.hex_input().clone())
  };
  let text = value.map(editable_hex).unwrap_or_default();
  field.update(cx, |field, cx| field.set_value(text, window, cx));
}

/// The hex value to edit: `#RRGGBB`, with `AA` after it for a see-through color, so applying the
/// field unchanged keeps the color as it was.
fn editable_hex(color: Hsla) -> String {
  let alpha = (color.to_rgb().a.clamp(0.0, 1.0) * 255.0).round() as u8;
  if alpha == 255 {
    hex(color)
  } else {
    format!("{}{alpha:02X}", hex(color))
  }
}

pub(crate) fn hex(color: Hsla) -> String {
  let rgba = color.to_rgb();
  let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
  format!(
    "#{:02X}{:02X}{:02X}",
    channel(rgba.r),
    channel(rgba.g),
    channel(rgba.b)
  )
}

impl RenderOnce for ColorPicker {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let size = ControlSize::Base;
    let state = self.state;
    let panel = window.use_keyed_state((self.id.clone(), "panel"), cx, |_, cx| PanelState {
      focus: cx.focus_handle(),
      panel_focus: cx.focus_handle(),
      was_open: false,
      trigger: TriggerArea::default(),
    });
    let (focus, panel_focus, trigger_area) = {
      let panel = panel.read(cx);
      (
        panel.focus.clone(),
        panel.panel_focus.clone(),
        panel.trigger.clone(),
      )
    };
    // A default value reaches the hex field and the sliders here, as gpui-base asks.
    state.update(cx, |state, cx| state.sync_pending_value(window, cx));
    // Disabling closes the panel for good, as any close without a pick does.
    if self.disabled && state.read(cx).is_open() {
      cancel(&state, window, cx);
    }
    let (open, value, hex_input) = {
      let picker = state.read(cx);
      (
        picker.is_open(),
        picker.displayed_color(),
        picker.hex_input().clone(),
      )
    };
    // However the panel closes, by a pick, a hex value, Escape or a press outside, focus goes back
    // to the button if the panel had it.
    let closed = panel.read(cx).was_open && !open;
    if closed && (panel_focus.contains_focused(window, cx) || window.focused(cx).is_none()) {
      let focus = focus.clone();
      window.defer(cx, move |window, cx| focus.focus(window, cx));
    }
    panel.update(cx, |panel, _| panel.was_open = open);
    let set_open = {
      let state = state.clone();
      move |open: bool, window: &mut Window, cx: &mut App| {
        if open {
          state.update(cx, |state, cx| state.set_open(true, cx));
        } else {
          cancel(&state, window, cx);
        }
      }
    };
    let shown: SharedString = value.map(hex).unwrap_or_else(|| "No color".into()).into();
    let focused = focus.is_focused(window);
    let (ring, hover) = (palette.focus_ring, palette.surface_hover);

    let sample = |color: Option<Hsla>, side: f32| {
      div()
        .size(px(side))
        .flex_none()
        .rounded(Radius::Small.px())
        .border_1()
        .border_color(palette.border_strong)
        .bg(color.unwrap_or(palette.surface))
    };

    let popup = open.then(|| {
      let close = set_open.clone();
      let swatches = self.swatches.iter().enumerate().map(|(ix, color)| {
        let state = state.clone();
        let selected = value.is_some_and(|value| same_color(value, *color));
        div().id(("swatch", ix)).test_support().child(
          ColorSwatch::new(("color", ix), *color)
            .selected(selected)
            .on_click(move |color, _, window, cx| {
              state.update(cx, |state, cx| state.select_color(color, window, cx));
            })
            .size(px(24.0))
            .rounded(Radius::Small.px())
            .border_1()
            .border_color(palette.border_strong)
            .bg(*color)
            .when(selected, |this| this.shadow(vec![focus_ring(palette.text)]))
            .focus_visible(move |style| style.shadow(vec![focus_ring(ring)])),
        )
      });
      deferred(
        anchored().snap_to_window().child(
          div()
            .id("color-panel")
            .test_support()
            .key_context(PICKER_PANEL)
            .track_focus(&panel_focus)
            .occlude()
            .w(px(240.0))
            .flex()
            .flex_col()
            .gap(Space::Base.px())
            .mt(Space::Small400.px())
            .p(Space::Base.px())
            .rounded(Radius::Large.px())
            .border_1()
            .border_color(palette.border)
            .bg(palette.surface)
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
              div()
                .flex()
                .flex_wrap()
                .gap(Space::Small200.px())
                .children(swatches),
            )
            .child(TextField::new(&hex_input).label("Hex")),
        ),
      )
      .priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY))
    });

    let root = gpui_base::ColorPicker::new(self.id)
      .open(open)
      .disabled(self.disabled)
      .track_focus(&focus)
      .when_some(self.label.clone(), |this, label| {
        this.accessibility_label(label)
      })
      .on_open_change({
        let set_open = set_open.clone();
        move |open, window, cx| set_open(open, window, cx)
      })
      .flex()
      .flex_col()
      .when(self.disabled, |this| this.opacity(DISABLED_OPACITY))
      .child(
        panel.read(cx).trigger.around(
          div()
            .id("trigger")
            .test_support()
            .flex()
            .items_center()
            .gap(Space::Small200.px())
            .h(size.height())
            .px(Space::Small200.px())
            .rounded(size.radius().px())
            .border_1()
            .border_color(palette.border_strong)
            .bg(palette.surface)
            .text_size(size.text().px())
            .text_color(palette.text)
            .when(focused, |this| this.shadow(vec![focus_ring(ring)]))
            .when(!self.disabled, |this| {
              let set_open = set_open.clone();
              this
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(move |_, window, cx| set_open(!open, window, cx))
            })
            .child(sample(value, 20.0))
            .child(
              div()
                .font_family("Menlo")
                .child(readable_once("value", shown)),
            ),
        ),
      )
      // At the bottom edge of the field, so the anchored panel opens under it.
      .child(div().relative().h_0().children(popup));

    div()
      .flex()
      .flex_col()
      .items_start()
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

#[cfg(test)]
mod tests {
  use super::{editable_hex, hex, same_color};

  #[test]
  fn hex_writes_the_red_green_and_blue_channels() {
    assert_eq!(hex(gpui::rgb(0x3366ff).into()), "#3366FF");
    assert_eq!(hex(gpui::black()), "#000000");
    assert_eq!(hex(gpui::white()), "#FFFFFF");
  }

  #[test]
  fn an_editable_hex_keeps_the_alpha_of_a_see_through_color() {
    assert_eq!(editable_hex(gpui::red()), "#FF0000");
    assert_eq!(editable_hex(gpui::red().opacity(0.5)), "#FF000080");
  }

  #[test]
  fn colors_differ_by_how_see_through_they_are() {
    let red = gpui::red();
    assert!(same_color(red, red));
    assert!(!same_color(red, red.opacity(0.5)));
    assert!(same_color(
      gpui::rgb(0x3366ff).into(),
      gpui::rgb(0x3366ff).into()
    ));
  }
}
