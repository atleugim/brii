//! EmptyState: what a screen shows when it has nothing yet, and how to start.

use gpui::{
  AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div,
  prelude::*, px,
};

use crate::components::text::readable_heading;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// An icon, a heading, its children as the explanation, and the actions that fill the screen,
/// centered.
///
/// ```ignore
/// EmptyState::new("orders").heading("No orders yet")
///   .child(paragraph("Orders show here once customers buy."))
///   .actions([Button::new("share", "Share your store")])
/// ```
#[derive(IntoElement)]
pub struct EmptyState {
  id: ElementId,
  icon: IconName,
  heading: SharedString,
  actions: Vec<AnyElement>,
  children: Vec<AnyElement>,
}

impl EmptyState {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      icon: IconName::Inbox,
      heading: SharedString::default(),
      actions: Vec::new(),
      children: Vec::new(),
    }
  }

  pub fn heading(mut self, heading: impl Into<SharedString>) -> Self {
    self.heading = heading.into();
    self
  }

  /// The mark over the heading, an inbox unless set.
  pub fn icon(mut self, icon: IconName) -> Self {
    self.icon = icon;
    self
  }

  pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
    self.actions = actions
      .into_iter()
      .map(IntoElement::into_any_element)
      .collect();
    self
  }
}

impl gpui::ParentElement for EmptyState {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

impl RenderOnce for EmptyState {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    div()
      .id(self.id)
      .flex()
      .flex_col()
      .items_center()
      .gap(Space::Base.px())
      .py(Space::Large500.px())
      .px(Space::Large300.px())
      .child(
        div()
          .size(px(56.0))
          .flex()
          .items_center()
          .justify_center()
          .rounded(Radius::Full.px())
          .bg(palette.surface_active)
          .child(
            icon(self.icon)
              .size(IconSize::Large)
              .color(palette.text_secondary),
          ),
      )
      .child(
        div()
          .text_size(TextSize::Large.px())
          .line_height(TextSize::Large.line_height())
          .font_weight(FontWeight::SEMIBOLD)
          .text_color(palette.text)
          .child(readable_heading("heading", self.heading)),
      )
      .child(
        div()
          .max_w(px(420.0))
          .flex()
          .flex_col()
          .items_center()
          .gap(Space::Small200.px())
          .text_size(TextSize::Base.px())
          .text_color(palette.text_secondary)
          .children(self.children),
      )
      .when(!self.actions.is_empty(), |this| {
        this.child(
          div()
            .flex()
            .gap(Space::Small200.px())
            .pt(Space::Small200.px())
            .children(self.actions),
        )
      })
  }
}
