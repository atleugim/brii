//! Popover: a small panel that opens from a button, for content that is not a list of actions.

use gpui::{AnyElement, App, ElementId, IntoElement, RenderOnce, Window, div, prelude::*, px};

use crate::components::button::Button;
use crate::theme::Theme;
use crate::tokens::{Radius, Space};

/// A panel under its button, with its children in a column, such as a short form or a filter.
/// It opens and closes from the button, and closes with Escape or a press outside it. For a list
/// of actions use [`crate::Menu`].
///
/// ```ignore
/// Popover::new("filters", Button::new("open", "Filters").disclosure())
///   .child(Checkbox::new("paid").label("Paid"))
/// ```
#[derive(IntoElement)]
pub struct Popover {
  id: ElementId,
  trigger: Button,
  children: Vec<AnyElement>,
}

impl Popover {
  pub fn new(id: impl Into<ElementId>, trigger: Button) -> Self {
    Self {
      id: id.into(),
      trigger,
      children: Vec::new(),
    }
  }
}

impl gpui::ParentElement for Popover {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

impl RenderOnce for Popover {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let focus = window
      .use_keyed_state((self.id.clone(), "panel"), cx, |_, cx| cx.focus_handle())
      .read(cx)
      .clone();
    let disabled = self.trigger.is_disabled();
    let children = self.children;
    let panel_focus = focus.clone();
    // In a row of its own, so a column around it does not stretch the button.
    let popover = gpui_base::Popover::new(self.id)
      .trigger(self.trigger.opens_popup())
      .when(disabled, |this| this.open(false))
      .track_focus(&focus)
      .content(move |_, _, cx| {
        let palette = *Theme::palette(cx);
        div()
          .id("panel")
          .track_focus(&panel_focus)
          .flex()
          .flex_col()
          .gap(Space::Small200.px())
          .min_w(px(220.0))
          .max_w(px(360.0))
          .p(Space::Base.px())
          .mt(Space::Small400.px())
          .rounded(Radius::Large.px())
          .border_1()
          .border_color(palette.border)
          .bg(palette.surface)
          .text_color(palette.text)
          .shadow(vec![gpui::BoxShadow {
            color: gpui::black().opacity(0.16),
            offset: gpui::point(px(0.0), px(6.0)),
            blur_radius: px(18.0),
            spread_radius: px(-4.0),
            inset: false,
          }])
          .children(children)
      });
    div().flex().child(popover)
  }
}
