//! Breadcrumbs: the pages above the current one, each a link back to it.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, Role, SharedString, Window, div, prelude::*};
use gpui_base::TestSupportExt as _;

use crate::components::link::Link;
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Space, TextSize};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// The pages above the current one, from the top, each a link, then the current page:
///
/// ```ignore
/// Breadcrumbs::new("path")
///   .link("Products", |window, cx| {})
///   .link("Shoes", |window, cx| {})
///   .current("Trail runner")
/// ```
///
/// Assistive technology hears a navigation named "Breadcrumbs" holding a list, with the current
/// page described as such.
#[derive(IntoElement)]
pub struct Breadcrumbs {
  id: ElementId,
  links: Vec<(SharedString, Handler)>,
  current: Option<SharedString>,
}

impl Breadcrumbs {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      links: Vec::new(),
      current: None,
    }
  }

  /// A page above the current one, and what opening it does.
  pub fn link(
    mut self,
    label: impl Into<SharedString>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
  ) -> Self {
    self.links.push((label.into(), Rc::new(on_click)));
    self
  }

  /// The page the person is on, last and not a link.
  pub fn current(mut self, label: impl Into<SharedString>) -> Self {
    self.current = Some(label.into());
    self
  }
}

impl RenderOnce for Breadcrumbs {
  fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let separator = move || {
      icon(IconName::ChevronRight)
        .size(IconSize::Small)
        .color(palette.text_secondary)
    };
    let has_current = self.current.is_some();
    let count = self.links.len();

    let links = self
      .links
      .into_iter()
      .enumerate()
      .map(|(ix, (label, on_click))| {
        let last = ix + 1 == count && !has_current;
        div()
          .id(("crumb", ix))
          .role(Role::ListItem)
          .flex()
          .items_center()
          .gap(Space::Small400.px())
          .child(Link::new(("link", ix), label).on_click(move |_, window, cx| on_click(window, cx)))
          .when(!last, |this| this.child(separator()))
      });

    let current = self.current.map(|label| {
      div()
        .id("current")
        .test_support()
        .role(Role::ListItem)
        .aria_label(label.clone())
        .aria_description("Current page")
        .text_color(palette.text)
        .child(readable_once("label", label))
    });

    div()
      .id(self.id)
      .test_support()
      .role(Role::Navigation)
      .aria_label("Breadcrumbs")
      .child(
        div()
          .id("list")
          .role(Role::List)
          .flex()
          .flex_wrap()
          .items_center()
          .gap(Space::Small400.px())
          .text_size(TextSize::Base.px())
          .line_height(TextSize::Base.line_height())
          .children(links)
          .children(current),
      )
  }
}
