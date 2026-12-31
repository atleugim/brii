//! Pagination: moves between the pages of a long list.

use std::rc::Rc;

use gpui::{
  App, ElementId, IntoElement, RenderOnce, Role, SharedString, Window, div, prelude::*, px,
};
use gpui_base::{LogicalStyledExt as _, TestSupportExt as _};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A previous and a next button around "Page 2 of 5". Pages count from 1; a button that would go
/// past the first or the last page is disabled.
#[derive(IntoElement)]
pub struct Pagination {
  id: ElementId,
  page: usize,
  pages: usize,
  on_change: Option<ChangeHandler>,
}

impl Pagination {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      page: 1,
      pages: 1,
      on_change: None,
    }
  }

  /// The page shown, from 1.
  pub fn page(mut self, page: usize) -> Self {
    self.page = page;
    self
  }

  pub fn pages(mut self, pages: usize) -> Self {
    self.pages = pages;
    self
  }

  /// Called with the page to show.
  pub fn on_change(mut self, on_change: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
    self.on_change = Some(Rc::new(on_change));
    self
  }
}

impl RenderOnce for Pagination {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let pages = self.pages.max(1);
    let page = self.page.clamp(1, pages);
    let handles = window
      .use_keyed_state((self.id.clone(), "steps"), cx, |_, cx| {
        [cx.focus_handle(), cx.focus_handle()]
      })
      .read(cx)
      .clone();
    let step = |id: &'static str,
                label: &'static str,
                mark: IconName,
                to: Option<usize>,
                focus: &gpui::FocusHandle| {
      let (ring, hover) = (palette.focus_ring, palette.surface_hover);
      let on_change = self.on_change.clone();
      gpui_base::Button::new(id)
        .track_focus(focus)
        .accessibility_label(label)
        .disabled(to.is_none())
        .when_some(to.zip(on_change), |this, (to, on_change)| {
          this.on_click(move |_, window, cx| on_change(&to, window, cx))
        })
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(Radius::Base.px())
        .border_1()
        .border_color(palette.border_strong)
        .bg(palette.surface)
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
        .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY)))
        .child(icon(mark).size(IconSize::Base).color(palette.text))
    };
    // In a right-to-left layout the row runs the other way, and so do the chevrons.
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    let (back, on) = if rtl {
      (IconName::ChevronRight, IconName::ChevronLeft)
    } else {
      (IconName::ChevronLeft, IconName::ChevronRight)
    };
    let previous = step(
      "previous",
      "Previous page",
      back,
      (page > 1).then(|| page - 1),
      &handles[0],
    );
    let next = step(
      "next",
      "Next page",
      on,
      (page < pages).then(|| page + 1),
      &handles[1],
    );
    // Left and Right move between the two buttons, past a disabled one, the other way round in
    // a right-to-left layout.
    let enabled = [page > 1, page < pages];
    let arrows = move |event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut App| {
      let forward = match event.keystroke.key.as_str() {
        "right" => !rtl,
        "left" => rtl,
        _ => return,
      };
      let target = usize::from(forward);
      if enabled[target] && !handles[target].is_focused(window) {
        handles[target].focus(window, cx);
        cx.stop_propagation();
      }
    };
    div()
      .id(self.id)
      .test_support()
      .role(Role::Navigation)
      .aria_label("Pagination")
      .on_key_down(arrows)
      .flex_row_dir(cx)
      .items_center()
      .gap(Space::Small200.px())
      .child(previous)
      .child(
        div()
          .text_size(TextSize::Small.px())
          .text_color(palette.text_secondary)
          .child(readable_once(
            "position",
            SharedString::from(format!("Page {page} of {pages}")),
          )),
      )
      .child(next)
  }
}
