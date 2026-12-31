//! List: items in a column, each behind a bullet or its number.

use gpui::{
  AnyElement, App, ElementId, IntoElement, RenderOnce, Role, SharedString, Window, div, prelude::*,
  px,
};
use gpui_base::TestSupportExt as _;

use crate::theme::Theme;
use crate::tokens::{Space, TextSize};

/// Its children as the items of a list, bulleted unless [`List::numbered`].
#[derive(IntoElement)]
pub struct List {
  id: ElementId,
  numbered: bool,
  children: Vec<AnyElement>,
}

impl List {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      numbered: false,
      children: Vec::new(),
    }
  }

  /// Numbers the items, for steps that go in order.
  pub fn numbered(mut self, numbered: bool) -> Self {
    self.numbered = numbered;
    self
  }
}

impl gpui::ParentElement for List {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

impl RenderOnce for List {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let numbered = self.numbered;
    let items = self.children.into_iter().enumerate().map(|(ix, child)| {
      let marker: SharedString = if numbered {
        format!("{}.", ix + 1).into()
      } else {
        "•".into()
      };
      div()
        .id(("item", ix))
        .test_support()
        .role(Role::ListItem)
        .flex()
        .gap(Space::Small200.px())
        .child(
          div()
            .flex_none()
            .min_w(px(16.0))
            .text_color(palette.text_secondary)
            .child(marker),
        )
        .child(div().flex_1().min_w_0().child(child))
    });
    div()
      .id(self.id)
      .test_support()
      .role(Role::List)
      .flex()
      .flex_col()
      .gap(Space::Small400.px())
      .text_size(TextSize::Base.px())
      .line_height(TextSize::Base.line_height())
      .text_color(palette.text)
      .children(items)
  }
}
