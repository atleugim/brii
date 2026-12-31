//! DescriptionList: terms and what each one is, such as the details of an order.

use gpui::{
  AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div,
  prelude::*, px,
};

use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{Space, TextSize};

/// Rows of a term on the left and its description on the right, with a line between rows.
///
/// ```ignore
/// DescriptionList::new("order").item("Status", text("Paid")).item("Total", text("$42.00"))
/// ```
#[derive(IntoElement)]
pub struct DescriptionList {
  id: ElementId,
  items: Vec<(SharedString, AnyElement)>,
}

impl DescriptionList {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      items: Vec::new(),
    }
  }

  pub fn item(mut self, term: impl Into<SharedString>, description: impl IntoElement) -> Self {
    self
      .items
      .push((term.into(), description.into_any_element()));
    self
  }
}

impl RenderOnce for DescriptionList {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let rows = self
      .items
      .into_iter()
      .enumerate()
      .map(|(ix, (term, description))| {
        div()
          .id(("row", ix))
          .flex()
          .flex_wrap()
          .gap(Space::Base.px())
          .py(Space::Small200.px())
          .when(ix > 0, |this| {
            this.border_t_1().border_color(palette.border)
          })
          .child(
            div()
              .w(px(160.0))
              .flex_none()
              .font_weight(FontWeight::MEDIUM)
              .text_color(palette.text_secondary)
              .child(readable_once("term", term)),
          )
          .child(div().flex_1().min_w(px(160.0)).child(description))
      });
    div()
      .id(self.id)
      .flex()
      .flex_col()
      .text_size(TextSize::Base.px())
      .line_height(TextSize::Base.line_height())
      .text_color(palette.text)
      .children(rows)
  }
}
