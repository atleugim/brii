//! RadioGroup: picks one option out of a few, all of them in view.

use std::rc::Rc;

use gpui::{
  App, Axis, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*,
  px,
};

use crate::components::checkbox::focus_visible;
use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

const DOT_SIZE: f32 = 16.0;

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One choice of a [`RadioGroup`]: the value the app keeps, the label the person reads, and an
/// optional sentence under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioOption {
  value: SharedString,
  label: SharedString,
  details: Option<SharedString>,
  disabled: bool,
}

impl RadioOption {
  pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    Self {
      value: value.into(),
      label: label.into(),
      details: None,
      disabled: false,
    }
  }

  pub fn details(mut self, details: impl Into<SharedString>) -> Self {
    self.details = Some(details.into());
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

/// A titled list of options with a round mark each, of which one is picked. The group is one
/// stop for Tab; the arrow keys move between the options and pick them, as gpui-base's group
/// does. For many options, or little room, use a [`crate::Select`].
///
/// ```ignore
/// RadioGroup::new("shipping").label("Shipping")
///   .options([RadioOption::new("standard", "Standard").details("3 to 5 days")])
///   .value(Some("standard"))
///   .on_change(|value, _, _| {})
/// ```
#[derive(IntoElement)]
pub struct RadioGroup {
  id: ElementId,
  label: Option<SharedString>,
  options: Vec<RadioOption>,
  value: Option<SharedString>,
  horizontal: bool,
  disabled: bool,
  on_change: Option<ChangeHandler>,
}

impl RadioGroup {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      label: None,
      options: Vec::new(),
      value: None,
      horizontal: false,
      disabled: false,
      on_change: None,
    }
  }

  /// What the group asks, above the options.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  pub fn options(mut self, options: impl IntoIterator<Item = RadioOption>) -> Self {
    self.options = options.into_iter().collect();
    self
  }

  /// The value of the picked option, or none.
  pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
    self.value = value.map(Into::into);
    self
  }

  /// Lays the options out in a row, for two or three short ones.
  pub fn horizontal(mut self, horizontal: bool) -> Self {
    self.horizontal = horizontal;
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Called with the value of the option the person picked.
  pub fn on_change(
    mut self,
    on_change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_change = Some(Rc::new(on_change));
    self
  }
}

impl RenderOnce for RadioGroup {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let size = self.options.len();
    let radios = self
      .options
      .into_iter()
      .enumerate()
      .map(|(index, option)| {
        let id = ElementId::from(option.value.clone());
        let focus_handle = window
          .use_keyed_state((self.id.clone(), option.value.clone()), cx, |_, cx| {
            cx.focus_handle()
          })
          .read(cx)
          .clone();
        let focused = focus_visible(&focus_handle, window);
        let checked = self.value.as_ref() == Some(&option.value);
        let disabled = self.disabled || option.disabled;
        let on_change = self.on_change.clone();
        let value = option.value.clone();

        let dot = div()
          .flex_none()
          .flex()
          .items_center()
          .justify_center()
          .size(px(DOT_SIZE))
          .mt(px(1.0))
          .rounded(Radius::Full.px())
          .map(|this| {
            if checked {
              this.bg(palette.brand)
            } else {
              this
                .bg(palette.surface_input)
                .border_1()
                .border_color(palette.border_strong)
            }
          })
          .when(focused, |this| {
            this.shadow(vec![focus_ring(palette.focus_ring)])
          })
          .when(checked, |this| {
            this.child(
              div()
                .size(px(6.0))
                .rounded(Radius::Full.px())
                .bg(palette.on_brand),
            )
          });

        gpui_base::Radio::new(id)
          .checked(checked)
          .disabled(disabled)
          .track_focus(&focus_handle)
          .accessibility_label(option.label.clone())
          .set_position(index + 1, size)
          .when_some(on_change, |this, on_change| {
            this.on_change(move |_, _, window, cx| on_change(&value, window, cx))
          })
          .flex()
          .items_start()
          .gap(Space::Small200.px())
          .cursor_pointer()
          .styles(|styles| {
            styles.disabled(|style| style.opacity(DISABLED_OPACITY).cursor_default())
          })
          .child(dot)
          .child(
            div()
              .flex()
              .flex_col()
              .gap(Space::Small500.px())
              .child(
                div()
                  .text_size(TextSize::Base.px())
                  .line_height(TextSize::Base.line_height())
                  .text_color(palette.text)
                  .child(option.label),
              )
              .when_some(option.details, |this, details| {
                this.child(
                  div()
                    .text_size(TextSize::Small.px())
                    .line_height(TextSize::Small.line_height())
                    .text_color(palette.text_secondary)
                    .child(readable_once("details", details)),
                )
              }),
          )
      })
      .collect::<Vec<_>>();

    let group = gpui_base::RadioGroup::new(self.id)
      .axis(if self.horizontal {
        Axis::Horizontal
      } else {
        Axis::Vertical
      })
      .when_some(self.label.clone(), |this, label| this.aria_label(label))
      .flex()
      .when(self.horizontal, |this| {
        this.flex_row().gap(Space::Large100.px())
      })
      .when(!self.horizontal, |this| {
        this.flex_col().gap(Space::Small200.px())
      })
      .children(radios);

    div()
      .flex()
      .flex_col()
      .gap(Space::Small200.px())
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
      .child(group)
  }
}
