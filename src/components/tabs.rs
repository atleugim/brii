//! Tabs: switches between views of the same content, such as the filters of a list.

use std::rc::Rc;

use gpui::{
  App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One tab of [`Tabs`]: the value the app keeps and the label the person reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabItem {
  value: SharedString,
  label: SharedString,
  disabled: bool,
}

impl TabItem {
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

/// A row of tabs over a line, the selected one marked under its label. It draws only the tabs:
/// the app draws the view of the selected one below them. The list is one stop for Tab; the
/// arrow keys move between the tabs, and Enter or Space selects one, as gpui-base's list does.
///
/// ```ignore
/// Tabs::new("orders")
///   .tabs([TabItem::new("all", "All"), TabItem::new("open", "Open")])
///   .selected("all")
///   .on_select(|value, _, _| {})
/// ```
#[derive(IntoElement)]
pub struct Tabs {
  id: ElementId,
  tabs: Vec<TabItem>,
  selected: Option<SharedString>,
  on_select: Option<SelectHandler>,
}

impl Tabs {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      tabs: Vec::new(),
      selected: None,
      on_select: None,
    }
  }

  pub fn tabs(mut self, tabs: impl IntoIterator<Item = TabItem>) -> Self {
    self.tabs = tabs.into_iter().collect();
    self
  }

  /// The value of the selected tab.
  pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
    self.selected = Some(value.into());
    self
  }

  /// Called with the value of the tab the person selected.
  pub fn on_select(
    mut self,
    on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_select = Some(Rc::new(on_select));
    self
  }
}

impl RenderOnce for Tabs {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let size = self.tabs.len();
    let (ring, hover) = (palette.focus_ring, palette.surface_hover);
    let tabs = self.tabs.into_iter().enumerate().map(|(index, tab)| {
      let selected = self.selected.as_ref() == Some(&tab.value);
      let on_select = self.on_select.clone();
      let value = tab.value.clone();
      gpui_base::Tab::new(ElementId::from(tab.value.clone()))
        .selected(selected)
        .disabled(tab.disabled)
        .accessibility_label(tab.label.clone())
        .set_position(index + 1, size)
        .when_some(on_select, |this, on_select| {
          this.on_click(move |_, window, cx| on_select(&value, window, cx))
        })
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .h(px(36.0))
        .child(
          div()
            .flex()
            .items_center()
            .h(px(28.0))
            .px(Space::Base.px())
            .mt(Space::Small500.px())
            .rounded(Radius::Base.px())
            .text_size(TextSize::Base.px())
            .font_weight(FontWeight::MEDIUM)
            .text_color(if selected {
              palette.text
            } else {
              palette.text_secondary
            })
            .when(!tab.disabled, |this| {
              this.hover(move |style| style.bg(hover))
            })
            .child(tab.label),
        )
        .child(
          div()
            .absolute()
            .bottom_0()
            .left(Space::Small400.px())
            .right(Space::Small400.px())
            .h(px(2.0))
            .rounded(Radius::Full.px())
            .when(selected, |this| this.bg(palette.brand)),
        )
        .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
        .rounded(Radius::Base.px())
        .cursor_pointer()
        .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY).cursor_default()))
    });

    gpui_base::Tabs::new(self.id)
      .flex()
      .gap(Space::Small400.px())
      .border_b_1()
      .border_color(palette.border)
      .children(tabs)
  }
}
