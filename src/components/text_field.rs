//! TextField: a single line of text the person types, with its label, a hint and an error.

use gpui::{
  AnyElement, App, Entity, Focusable as _, FontWeight, IntoElement, MouseButton, RenderOnce, Role,
  SharedString, Window, div, prelude::*,
};
use gpui_base::input::{Input, InputAccessibility, InputBaseState, InputModeKind, InputState};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{ControlSize, Space, TextSize};

/// A text field around an [`InputState`] the caller owns, which holds the text, the placeholder
/// and whether it is masked, as for a password:
///
/// ```ignore
/// let name = cx.new(|cx| InputState::new(window, cx).placeholder("Ada Lovelace"));
/// // In render:
/// TextField::new(&name).label("Name").details("As it appears on your ID.")
/// ```
///
/// Subscribe to the state for `InputEvent::Change` to hear each edit.
///
/// The field owns the state's accessibility: it announces the editor as a text input with the
/// field's label (or the placeholder when there is none), and keeps a masked value to itself.
/// Set an id for UI tests with [`TextField::accessibility_id`], not on the state. The details and
/// the error are shown but not announced: gpui-base has no way to describe an editor.
#[derive(IntoElement)]
pub struct TextField {
  state: Entity<InputState>,
  label: Option<SharedString>,
  details: Option<SharedString>,
  error: Option<SharedString>,
  prefix: Option<IconName>,
  accessibility_id: Option<SharedString>,
  size: ControlSize,
  disabled: bool,
}

impl TextField {
  pub fn new(state: &Entity<InputState>) -> Self {
    Self {
      state: state.clone(),
      label: None,
      details: None,
      error: None,
      prefix: None,
      accessibility_id: None,
      size: ControlSize::Base,
      disabled: false,
    }
  }

  /// What the field is for, above it. Assistive technology announces it too.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// A sentence under the field that explains what goes in it.
  pub fn details(mut self, details: impl Into<SharedString>) -> Self {
    self.details = Some(details.into());
    self
  }

  /// What is wrong with the value, under the field, which turns red. `None` clears it.
  pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
    self.error = error.map(Into::into);
    self
  }

  /// An icon at the start of the field, such as [`IconName::Search`].
  pub fn prefix(mut self, prefix: IconName) -> Self {
    self.prefix = Some(prefix);
    self
  }

  /// A stable name for the field in the accessibility tree, for UI tests and automation.
  pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
    self.accessibility_id = Some(id.into());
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

impl RenderOnce for TextField {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let editor = Input::new(&self.state).into_any_element();
    field(
      &self.state,
      FieldParts {
        label: self.label,
        details: self.details,
        error: self.error,
        prefix: self.prefix,
        accessibility_id: self.accessibility_id,
        size: self.size,
        disabled: self.disabled,
        multi_line: false,
      },
      editor,
      window,
      cx,
    )
  }
}

/// What a field shows around its editor, shared by [`TextField`] and
/// [`TextArea`](super::TextArea).
pub(crate) struct FieldParts {
  pub(crate) label: Option<SharedString>,
  pub(crate) details: Option<SharedString>,
  pub(crate) error: Option<SharedString>,
  pub(crate) prefix: Option<IconName>,
  pub(crate) accessibility_id: Option<SharedString>,
  pub(crate) size: ControlSize,
  pub(crate) disabled: bool,
  /// Several lines: the box grows with them and the text starts at the top.
  pub(crate) multi_line: bool,
}

/// A field's box around `editor`, with its label, error and details, for a state of either kind.
pub(crate) fn field<M: InputModeKind>(
  state: &Entity<InputBaseState<M>>,
  parts: FieldParts,
  editor: AnyElement,
  window: &mut Window,
  cx: &mut App,
) -> impl IntoElement + use<M> {
  let palette = *Theme::palette(cx);
  let state = state.clone();
  let disabled = parts.disabled;
  let multi_line = parts.multi_line;
  let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
  let invalid = parts.error.is_some();

  // The field owns what assistive technology hears about the editor: built from its own props
  // on every frame. `set_disabled` only changes the state when the value differs.
  let presentation = state.read(cx).presentation();
  let placeholder = Some(presentation.placeholder().clone()).filter(|text| !text.is_empty());
  let role = if multi_line {
    Role::MultilineTextInput
  } else {
    Role::TextInput
  };
  let accessibility = InputAccessibility::new(Some(role))
    .with_label(parts.label.clone().or_else(|| placeholder.clone()))
    .with_placeholder(placeholder)
    .with_accessibility_id(parts.accessibility_id.clone())
    .with_value_exposed(!presentation.is_masked());
  state.update(cx, |state, cx| {
    state.set_disabled(disabled, cx);
    state.set_accessibility(accessibility);
  });

  let border = if invalid {
    palette.critical.text
  } else if focused {
    palette.focus_ring
  } else {
    palette.border_strong
  };

  let size = parts.size;
  let field = gpui_base::InputBase::new(("brii-text-field", state.entity_id()))
    .semantic_owner(state.entity_id())
    .focused(focused)
    .disabled(disabled)
    .flex()
    .gap(Space::Small300.px())
    .map(|this| {
      if multi_line {
        // As tall as its rows, with the room above and below a single line has.
        this
          .items_start()
          .min_h(size.height())
          .py((size.height() - size.text().line_height()) / 2.0)
      } else {
        this.items_center().h(size.height())
      }
    })
    .px(size.padding_x())
    .rounded(size.radius().px())
    .border_1()
    .border_color(border)
    .bg(palette.surface_input)
    .text_color(palette.text)
    .text_size(size.text().px())
    .when(focused, |this| {
      this.shadow(vec![focus_ring(border.opacity(0.25))])
    })
    .when(disabled, |this| this.opacity(DISABLED_OPACITY))
    .when(!disabled, |this| {
      let state = state.clone();
      this
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
          // A click on the padding still puts the caret in the text.
          if !window.default_prevented() {
            state.update(cx, |state, cx| state.focus(window, cx));
            window.prevent_default();
          }
        })
    })
    .when_some(parts.prefix, |this, prefix| {
      this.child(
        icon(prefix)
          .size(IconSize::Small)
          .color(palette.text_secondary),
      )
    })
    .child(div().flex_1().min_w_0().child(editor));

  let note = |id: &'static str, text: SharedString, color| {
    div()
      .text_size(TextSize::Small.px())
      .line_height(TextSize::Small.line_height())
      .text_color(color)
      .child(readable_once(id, text))
  };

  // An id of its own, so the notes of two fields saying the same are told apart.
  div()
    .id(("brii-text-field-root", state.entity_id()))
    .flex()
    .flex_col()
    .gap(Space::Small400.px())
    .when_some(parts.label, |this, label| {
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
    .when_some(parts.error, |this, error| {
      this.child(
        div()
          .flex()
          .items_center()
          .gap(Space::Small400.px())
          .child(
            icon(IconName::CircleAlert)
              .size(IconSize::Small)
              .color(palette.critical.text),
          )
          .child(note("error", error, palette.critical.text)),
      )
    })
    .when_some(parts.details, |this, details| {
      this.child(note("details", details, palette.text_secondary))
    })
}
