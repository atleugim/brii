//! Select: picks one option out of a list that opens from a field.

use std::rc::Rc;

use gpui::{
  App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString, Window, div, prelude::*,
};
use gpui_base::Selectable;

use crate::components::checkbox::focus_visible;
use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::popup_list::{Row, arrow_keys, guard, list_scroll, row_focus, surface};
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{ControlSize, Space, TextSize};

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One choice of a [`Select`]: the value the app keeps, and the label the person reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectOption {
  pub value: SharedString,
  pub label: SharedString,
}

impl SelectOption {
  pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    Self {
      value: value.into(),
      label: label.into(),
    }
  }
}

/// A select. Its list opens on the picked option; Up, Down, Home and End move between options,
/// Enter picks one, and Escape closes the list. Its value is the caller's: render the value
/// [`Select::on_change`] reports back through [`Select::value`].
///
/// ```ignore
/// Select::new("theme")
///   .label("Theme")
///   .options([SelectOption::new("light", "Light"), SelectOption::new("dark", "Dark")])
///   .value(Some(self.theme.clone()))
///   .on_change(cx.listener(|this, value, _, cx| { this.theme = value.clone(); cx.notify() }))
/// ```
#[derive(IntoElement)]
pub struct Select {
  id: ElementId,
  label: Option<SharedString>,
  placeholder: SharedString,
  options: Vec<SelectOption>,
  value: Option<SharedString>,
  size: ControlSize,
  disabled: bool,
  on_change: Option<ChangeHandler>,
}

impl Select {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      label: None,
      placeholder: "Select".into(),
      options: Vec::new(),
      value: None,
      size: ControlSize::Base,
      disabled: false,
      on_change: None,
    }
  }

  /// What the select is for, above it. Assistive technology announces it too.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// What the field says while nothing is picked.
  pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
    self.placeholder = placeholder.into();
    self
  }

  pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
    self.options.extend(options);
    self
  }

  /// The value of the picked option, or `None` for none.
  pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
    self.value = value.map(Into::into);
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

  /// Called with the value of the option the person picked.
  pub fn on_change(
    mut self,
    on_change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_change = Some(Rc::new(on_change));
    self
  }
}

impl RenderOnce for Select {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let id = self.id.clone();
    let enabled = vec![true; self.options.len()];
    let keys = self
      .options
      .iter()
      .map(|option| option.value.clone())
      .collect();
    let scroll = list_scroll(&self.id, window, cx);
    let rows = row_focus(&self.id, keys, &enabled, &scroll, window, cx);
    let (handles, list_focus) = (rows.handles, rows.surface);
    let initial = self
      .options
      .iter()
      .position(|option| Some(&option.value) == self.value.as_ref())
      .or((!self.options.is_empty()).then_some(0));
    let picked = self
      .options
      .iter()
      .find(|option| Some(&option.value) == self.value.as_ref())
      .map(|option| option.label.clone());
    let trigger = Trigger {
      id: (self.id.clone(), "trigger").into(),
      text: picked.clone().unwrap_or_else(|| self.placeholder.clone()),
      placeholder: picked.is_none(),
      // Without a label, the placeholder names the field, as it does a text field.
      name: self
        .label
        .clone()
        .unwrap_or_else(|| self.placeholder.clone()),
      size: self.size,
      disabled: self.disabled,
      open: false,
    };

    let options = self.options;
    let value = self.value;
    let on_change = self.on_change;
    let popover = gpui_base::Popover::new(self.id)
      .trigger(trigger)
      .when(self.disabled, |this| this.open(false))
      .when_some(initial, |this, initial| this.track_focus(&handles[initial]))
      .on_open_change({
        let scroll = scroll.clone();
        move |open, _, _| {
          if *open {
            scroll.scroll_to_item(initial.unwrap_or(0));
          }
        }
      })
      .content(move |_, _, cx| {
        let palette = *Theme::palette(cx);
        let popover = cx.entity();
        let rows = options.into_iter().enumerate().map(|(index, option)| {
          let selected = Some(&option.value) == value.as_ref();
          let popover = popover.clone();
          let on_change = on_change.clone();
          let focus = handles[index].clone();
          Row {
            id: ElementId::from(index),
            role: Role::ListBoxOption,
            label: option.label,
            icon: None,
            color: None,
            trailing: selected.then(|| {
              icon(IconName::Check)
                .size(IconSize::Small)
                .color(palette.brand)
                .into_any_element()
            }),
            selected,
            disabled: false,
            focus,
            on_click: Box::new(move |_, window, cx| {
              popover.update(cx, |popover, cx| popover.dismiss(window, cx));
              if let Some(on_change) = &on_change {
                on_change(&option.value, window, cx);
              }
            }),
          }
          .render(&palette)
        });
        surface((id.clone(), "options"), &list_focus, &scroll, cx)
          .role(Role::ListBox)
          .on_key_down(arrow_keys(handles.clone(), enabled.clone(), scroll.clone()))
          .children(rows)
      });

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
            .child(label),
        )
      })
      .child(guard(self.disabled, popover))
  }
}

/// The field a select opens from. It shows the picked option and a chevron.
#[derive(IntoElement)]
struct Trigger {
  id: ElementId,
  text: SharedString,
  placeholder: bool,
  name: SharedString,
  size: ControlSize,
  disabled: bool,
  open: bool,
}

impl Selectable for Trigger {
  fn selected(mut self, selected: bool) -> Self {
    self.open = selected;
    self
  }

  fn is_selected(&self) -> bool {
    self.open
  }
}

impl RenderOnce for Trigger {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let focus_handle = window
      .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
      .read(cx)
      .clone();
    let focused = self.open || focus_visible(&focus_handle, window);
    let border = if focused {
      palette.focus_ring
    } else {
      palette.border_strong
    };
    let hover = palette.surface_hover;

    gpui_base::Button::new(self.id)
      .role(Role::ComboBox)
      .aria_expanded(self.open)
      .accessibility_label(self.name)
      .aria_value(self.text.clone())
      .track_focus(&focus_handle)
      .disabled(self.disabled)
      // A click of its own lets assistive technology press the field: GPUI turns the press into
      // the mouse press the list opens on.
      .on_click(|_, _, _| {})
      .w_full()
      .h(self.size.height())
      .px(self.size.padding_x())
      .gap(Space::Small200.px())
      .justify_between()
      .rounded(self.size.radius().px())
      .border_1()
      .border_color(border)
      .bg(palette.surface_input)
      .text_size(self.size.text().px())
      .text_color(if self.placeholder {
        palette.text_secondary
      } else {
        palette.text
      })
      .hover(move |style| style.bg(hover))
      .when(focused, |this| {
        this.shadow(vec![focus_ring(palette.focus_ring.opacity(0.25))])
      })
      .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY)))
      .child(div().flex_1().truncate().child(self.text))
      .child(
        icon(if self.open {
          IconName::ChevronUp
        } else {
          IconName::ChevronDown
        })
        .size(IconSize::Small)
        .color(palette.text_secondary),
      )
  }
}
