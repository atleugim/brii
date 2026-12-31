//! Checkbox: a box that turns one option on or off, with its label beside it.

use std::rc::Rc;

use gpui::{
  App, ElementId, FocusHandle, FontWeight, IntoElement, RenderOnce, SharedString, Window, div,
  prelude::*, px,
};
use gpui_base::CheckboxState;

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

const BOX_SIZE: f32 = 16.0;

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A checkbox. Its value is the caller's: render the value [`Checkbox::on_change`] reports back
/// through [`Checkbox::checked`].
#[derive(IntoElement)]
pub struct Checkbox {
  id: ElementId,
  label: Option<SharedString>,
  accessibility_label: Option<SharedString>,
  details: Option<SharedString>,
  checked: bool,
  indeterminate: bool,
  disabled: bool,
  on_change: Option<ChangeHandler>,
}

impl Checkbox {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      label: None,
      accessibility_label: None,
      details: None,
      checked: false,
      indeterminate: false,
      disabled: false,
      on_change: None,
    }
  }

  /// What the option is, beside the box. Clicking it toggles the box too.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// What assistive technology announces in place of the label, for a box shown without one,
  /// such as the one that picks a row of a table.
  pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
    self.accessibility_label = Some(label.into());
    self
  }

  /// A sentence under the label that explains the option.
  pub fn details(mut self, details: impl Into<SharedString>) -> Self {
    self.details = Some(details.into());
    self
  }

  pub fn checked(mut self, checked: bool) -> Self {
    self.checked = checked;
    self
  }

  /// Shows a dash: some of the options the box stands for are on and some off. It wins over
  /// [`Checkbox::checked`], whichever is called first. Clicking it turns them all on.
  pub fn indeterminate(mut self, indeterminate: bool) -> Self {
    self.indeterminate = indeterminate;
    self
  }

  fn state(&self) -> CheckboxState {
    if self.indeterminate {
      CheckboxState::Indeterminate
    } else if self.checked {
      CheckboxState::Checked
    } else {
      CheckboxState::Unchecked
    }
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Called with the value the box should take.
  pub fn on_change(mut self, on_change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
    self.on_change = Some(Rc::new(on_change));
    self
  }
}

impl RenderOnce for Checkbox {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let focus_handle = window
      .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
      .read(cx)
      .clone();
    let focused = focus_visible(&focus_handle, window);
    let state = self.state();
    let on = state != CheckboxState::Unchecked;
    let mark = match state {
      CheckboxState::Checked => Some(IconName::Check),
      CheckboxState::Indeterminate => Some(IconName::Minus),
      CheckboxState::Unchecked => None,
    };

    let indicator = div()
      .flex_none()
      .flex()
      .items_center()
      .justify_center()
      .size(px(BOX_SIZE))
      .mt(px(1.0))
      .rounded(Radius::Small.px())
      .border_1()
      .map(|this| {
        if on {
          this.bg(palette.brand).border_color(palette.brand)
        } else {
          this
            .bg(palette.surface_input)
            .border_color(palette.border_strong)
        }
      })
      .when(focused, |this| {
        this.shadow(vec![focus_ring(palette.focus_ring)])
      })
      .when_some(mark, |this, mark| {
        this.child(icon(mark).size(IconSize::XSmall).color(palette.on_brand))
      });

    let text = (self.label.is_some() || self.details.is_some()).then(|| {
      div()
        .flex()
        .flex_col()
        .gap(Space::Small500.px())
        .when_some(self.label.clone(), |this, label| {
          this.child(
            div()
              .text_size(TextSize::Base.px())
              .line_height(TextSize::Base.line_height())
              .font_weight(FontWeight::MEDIUM)
              .text_color(palette.text)
              .child(label),
          )
        })
        .when_some(self.details, |this, details| {
          this.child(
            div()
              .text_size(TextSize::Small.px())
              .line_height(TextSize::Small.line_height())
              .text_color(palette.text_secondary)
              .child(readable_once("details", details)),
          )
        })
    });

    gpui_base::Checkbox::new(self.id)
      .state(state)
      .disabled(self.disabled)
      .track_focus(&focus_handle)
      .when_some(self.accessibility_label.or(self.label), |this, label| {
        this.accessibility_label(label)
      })
      .when_some(self.on_change, |this, on_change| {
        this.on_change(move |state, _, window, cx| {
          on_change(&(state == CheckboxState::Checked), window, cx)
        })
      })
      .flex()
      .items_start()
      .gap(Space::Small200.px())
      .cursor_pointer()
      .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY).cursor_default()))
      .child(indicator)
      .children(text)
  }
}

/// Whether `handle` has the keyboard and got it from the keyboard, so a click shows no ring.
pub(crate) fn focus_visible(handle: &FocusHandle, window: &Window) -> bool {
  handle.is_focused(window) && window.last_input_was_keyboard()
}
