//! ButtonGroup: joined buttons for picking one of a few views or modes.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{ControlSize, Space};

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One of the buttons in a [`ButtonGroup`].
#[derive(Debug, Clone)]
pub struct ButtonGroupItem {
  value: SharedString,
  label: SharedString,
  disabled: bool,
}

impl ButtonGroupItem {
  pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    Self {
      value: value.into(),
      label: label.into(),
      disabled: false,
    }
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

/// A row of joined buttons where the selected one stays pressed, such as Day, Week and Month.
/// It is one stop for Tab; the arrow keys move between the buttons and Enter or Space picks one.
/// The app owns the selection: picking calls [`ButtonGroup::on_select`] with the item's value.
#[derive(IntoElement)]
pub struct ButtonGroup {
  id: ElementId,
  items: Vec<ButtonGroupItem>,
  selected: Option<SharedString>,
  on_select: Option<SelectHandler>,
}

impl ButtonGroup {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      items: Vec::new(),
      selected: None,
      on_select: None,
    }
  }

  pub fn items(mut self, items: impl IntoIterator<Item = ButtonGroupItem>) -> Self {
    self.items.extend(items);
    self
  }

  pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
    self.selected = Some(value.into());
    self
  }

  pub fn on_select(
    mut self,
    on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_select = Some(Rc::new(on_select));
    self
  }
}

impl RenderOnce for ButtonGroup {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let size = ControlSize::Base;
    let count = self.items.len();
    let buttons = self.items.into_iter().enumerate().map(|(ix, item)| {
      let pressed = self.selected.as_ref() == Some(&item.value);
      let on_select = self.on_select.clone();
      let value = item.value.clone();
      let (ring, hover, active) = (
        palette.focus_ring,
        palette.surface_hover,
        palette.surface_active,
      );
      let radius = size.radius().px();
      gpui_base::Toggle::new(ElementId::from(item.value.clone()))
        .pressed(pressed)
        .disabled(item.disabled)
        .when_some(on_select, |this, on_select| {
          this.on_change(move |_, _, window, cx| on_select(&value, window, cx))
        })
        .flex()
        .items_center()
        .h(size.height())
        .px(size.padding_x())
        .text_size(size.text().px())
        .text_color(palette.text)
        .bg(palette.surface)
        .border_color(palette.border_strong)
        .border_y_1()
        .border_l_1()
        .when(ix + 1 == count, |this| this.border_r_1())
        .when(ix == 0, |this| this.rounded_l(radius))
        .when(ix + 1 == count, |this| this.rounded_r(radius))
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
        .styles(move |styles| {
          styles
            .pressed(move |style| style.bg(active))
            .disabled(|style| style.opacity(DISABLED_OPACITY))
        })
        .child(readable_once("label", item.label))
    });
    div().child(
      gpui_base::ToggleGroup::new(self.id)
        .flex()
        .gap(Space::None.px())
        .children(buttons),
    )
  }
}
