//! PinInput: a short code of digits, such as one sent to verify a sign-in, one box per digit.

use gpui::{
  App, ElementId, Entity, Focusable as _, FontWeight, IntoElement, KeyDownEvent, MouseButton,
  RenderOnce, Role, SharedString, Window, div, prelude::*, px,
};
use gpui_base::{A11yDisabledExt as _, OtpEvent, OtpState, TestSupportExt as _};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{ControlSize, Space, TextSize};

/// One box per digit around an [`OtpState`] the caller owns, which sets how many there are and
/// whether the digits show:
///
/// ```ignore
/// let code = cx.new(|cx| OtpState::new(6, window, cx));
/// // In render:
/// PinInput::new("code", &code).label("Verification code")
/// ```
///
/// Digits fill the boxes from the left and Backspace takes the last one away. Subscribe to the
/// state for `OtpEvent::Complete` to hear when the last box is filled. Assistive technology hears
/// a text input named by the label that says how many digits it takes, and the code as its value
/// unless it is masked.
#[derive(IntoElement)]
pub struct PinInput {
  id: ElementId,
  state: Entity<OtpState>,
  label: Option<SharedString>,
  error: Option<SharedString>,
  size: ControlSize,
  disabled: bool,
}

impl PinInput {
  pub fn new(id: impl Into<ElementId>, state: &Entity<OtpState>) -> Self {
    Self {
      id: id.into(),
      state: state.clone(),
      label: None,
      error: None,
      size: ControlSize::Base,
      disabled: false,
    }
  }

  /// What the code is, above the boxes. Assistive technology announces it too.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// What is wrong with the code, under the boxes, which turn red. `None` clears it.
  pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
    self.error = error.map(Into::into);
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

impl RenderOnce for PinInput {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let disabled = self.disabled;
    let state = self.state.read(cx);
    let focused = !disabled && state.focus_handle(cx).is_focused(window);
    let caret = focused && state.cursor_visible(cx);
    let masked = state.is_masked();
    let length = state.len();
    let digits: Vec<char> = state.value().chars().collect();
    // The box the next digit goes in, or the last one once all are filled.
    let current = digits.len().min(length.saturating_sub(1));
    let invalid = self.error.is_some();
    // Square boxes a bit larger than a field, since each holds one digit to read at a glance.
    let (side, text) = match self.size {
      ControlSize::Base => (px(44.0), TextSize::Large),
      ControlSize::Small => (ControlSize::Small.height(), TextSize::Base),
    };
    let radius = self.size.radius().px();

    let cells = (0..length).map(|ix| {
      let here = focused && ix == current;
      let border = if invalid {
        palette.critical.text
      } else if here {
        palette.focus_ring
      } else {
        palette.border_strong
      };
      // Assistive technology hears the code as the input's value, not box by box.
      let shown = digits.get(ix).map(|&digit| {
        if masked {
          SharedString::new_static("●")
        } else {
          SharedString::from(digit.to_string())
        }
      });
      div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(side)
        .rounded(radius)
        .border_1()
        .border_color(border)
        .bg(palette.surface_input)
        .text_size(text.px())
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.text)
        .when(here, |this| {
          this.shadow(vec![focus_ring(border.opacity(0.25))])
        })
        .children(shown)
        // The caret waits in the empty box the next digit goes in.
        .when(here && caret && digits.len() < length, |this| {
          this.child(
            div()
              .absolute()
              .w(px(1.5))
              .h(text.line_height() * 0.8)
              .bg(palette.text),
          )
        })
    });

    let description = SharedString::from(format!("{length} digits"));
    let value = (!masked).then(|| state.value().clone());
    let focus_handle = state.focus_handle(cx).tab_stop(!disabled);
    let label = self.label.clone();
    div()
      .id(self.id)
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
      .child(
        // brii handles the keys itself rather than through gpui-base's `OtpInput`, whose focused
        // node has no role, so assistive technology hears the label when the boxes take focus.
        div()
          .id("boxes")
          .test_support()
          .role(Role::TextInput)
          .when_some(self.label, |this, label| this.aria_label(label))
          .aria_description(description)
          .when_some(value, |this, value| this.aria_value(value))
          .track_focus(&focus_handle)
          .flex()
          .gap(Space::Small300.px())
          .when(disabled, |this| this.opacity(DISABLED_OPACITY))
          .when(!disabled, |this| {
            let (click, keys) = (self.state.clone(), self.state.clone());
            this
              .cursor_text()
              .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                click.update(cx, |state, cx| state.focus(window, cx));
              })
              .on_key_down(move |event, window, cx| type_digit(&keys, event, window, cx))
          })
          .children(cells)
          .a11y_disabled(disabled),
      )
      .when_some(self.error, |this, error| {
        this.child(
          div()
            .flex()
            .items_center()
            .gap(Space::Small400.px())
            .text_size(TextSize::Small.px())
            .line_height(TextSize::Small.line_height())
            .text_color(palette.critical.text)
            .child(
              icon(IconName::CircleAlert)
                .size(IconSize::Small)
                .color(palette.critical.text),
            )
            .child(readable_once("error", error)),
        )
      })
  }
}

/// Puts a typed digit in the next box, or takes the last one away on Backspace.
fn type_digit(state: &Entity<OtpState>, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
  let keystroke = &event.keystroke;
  let modifiers = keystroke.modifiers;
  // Ctrl-1 is a shortcut of the application, not a digit.
  if (modifiers.control || modifiers.alt || modifiers.platform) && keystroke.key != "backspace" {
    return;
  }
  let typed = keystroke.key_char.as_deref().unwrap_or(&keystroke.key);
  let Some(value) = edited(state.read(cx), &keystroke.key, typed) else {
    return;
  };
  window.prevent_default();
  cx.stop_propagation();
  state.update(cx, |state, cx| {
    state.set_value(value, window, cx);
    cx.emit(OtpEvent::Change);
    if state.value().chars().count() == state.len() {
      cx.emit(OtpEvent::Complete);
    }
  });
}

/// The code after `key`, or `None` when the key leaves it as it is.
fn edited(state: &OtpState, key: &str, typed: &str) -> Option<String> {
  let mut digits: Vec<char> = state.value().chars().collect();
  if key == "backspace" {
    digits.pop()?;
  } else {
    let mut chars = typed.chars();
    let digit = chars.next().and_then(ascii_digit)?;
    if chars.next().is_some() || digits.len() >= state.len() {
      return None;
    }
    digits.push(digit);
  }
  Some(digits.into_iter().collect())
}

/// A digit, read from a full-width one too, as some keyboards type them.
fn ascii_digit(ch: char) -> Option<char> {
  if ch.is_ascii_digit() {
    return Some(ch);
  }
  let offset = (ch as u32).checked_sub('０' as u32)?;
  char::from_digit(offset, 10)
}
