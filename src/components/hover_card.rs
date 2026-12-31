//! HoverCard: a preview of what a link or a name leads to, while the pointer rests on it.

use gpui::{AnyElement, App, ElementId, IntoElement, RenderOnce, Window, div, prelude::*, px};

use gpui_base::TestSupportExt as _;

use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

const WIDTH: f32 = 280.0;

/// A card that opens over the page after the pointer rests on its trigger for a moment, and
/// closes a moment after it leaves both. The pointer can move onto the card, so it can hold a
/// link or a button:
///
/// ```ignore
/// HoverCard::new("ada", Link::new("ada-link", "Ada Lovelace"))
///   .child(paragraph("Wrote the first program."))
/// ```
///
/// It only ever adds to what the trigger already says or opens: keyboard and screen reader users
/// never reach it, so nothing the person needs may live only in the card.
#[derive(IntoElement)]
pub struct HoverCard {
  id: ElementId,
  trigger: AnyElement,
  children: Vec<AnyElement>,
}

impl HoverCard {
  pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
    Self {
      id: id.into(),
      trigger: trigger.into_any_element(),
      children: Vec::new(),
    }
  }
}

impl gpui::ParentElement for HoverCard {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

impl RenderOnce for HoverCard {
  fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let children = self.children;
    gpui_base::HoverCard::new(self.id)
      .trigger(self.trigger)
      .content(move |_, _, _| {
        div()
          .id("card")
          .w(px(WIDTH))
          .mb(Space::Small400.px())
          .p(Space::Base.px())
          .rounded(Radius::Large.px())
          .border_1()
          .border_color(palette.border)
          .bg(palette.surface)
          .shadow(vec![gpui::BoxShadow {
            color: gpui::black().opacity(0.16),
            offset: gpui::point(px(0.0), px(6.0)),
            blur_radius: px(18.0),
            spread_radius: px(-4.0),
            inset: false,
          }])
          .text_size(TextSize::Base.px())
          .line_height(TextSize::Base.line_height())
          .text_color(palette.text)
          .child(
            div()
              .id("brii-hover-card")
              .test_support()
              .flex()
              .flex_col()
              .gap(Space::Small200.px())
              .children(children),
          )
      })
  }
}
