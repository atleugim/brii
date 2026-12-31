//! TextArea: several lines of text the person types, such as a note or a description, with its
//! label, a hint and an error.

use gpui::{App, Entity, IntoElement, RenderOnce, SharedString, Window};
use gpui_base::input::{Textarea, TextareaState};

use crate::components::text_field::{FieldParts, field};
use crate::tokens::ControlSize;

/// A [`TextField`](super::TextField) for several lines, around a [`TextareaState`] the caller
/// owns. The state sets how tall it is: a number of rows, or growing with the text between two:
///
/// ```ignore
/// let note = cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 8).placeholder("Add a note"));
/// // In render:
/// TextArea::new(&note).label("Note").details("Only your team sees it.")
/// ```
///
/// Enter starts a new line. Subscribe to the state for `InputEvent::Change` to hear each edit.
/// Assistive technology hears a multi-line text input named by the label, or by the placeholder
/// when there is none.
#[derive(IntoElement)]
pub struct TextArea {
  state: Entity<TextareaState>,
  label: Option<SharedString>,
  details: Option<SharedString>,
  error: Option<SharedString>,
  accessibility_id: Option<SharedString>,
  size: ControlSize,
  disabled: bool,
}

impl TextArea {
  pub fn new(state: &Entity<TextareaState>) -> Self {
    Self {
      state: state.clone(),
      label: None,
      details: None,
      error: None,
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

impl RenderOnce for TextArea {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let editor = Textarea::new(&self.state).into_any_element();
    field(
      &self.state,
      FieldParts {
        label: self.label,
        details: self.details,
        error: self.error,
        prefix: None,
        accessibility_id: self.accessibility_id,
        size: self.size,
        disabled: self.disabled,
        multi_line: true,
      },
      editor,
      window,
      cx,
    )
  }
}
