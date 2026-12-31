//! Collapsible: a section that opens and closes under a header the person presses.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div,
  prelude::*,
};

use crate::components::focus::focus_ring;
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type ToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A header with a chevron, and its children under it while open. The app owns whether it is
/// open: pressing the header calls [`Collapsible::on_toggle`] with the state asked for.
#[derive(IntoElement)]
pub struct Collapsible {
  id: ElementId,
  label: SharedString,
  open: bool,
  on_toggle: Option<ToggleHandler>,
  children: Vec<AnyElement>,
}

impl Collapsible {
  pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
    Self {
      id: id.into(),
      label: label.into(),
      open: false,
      on_toggle: None,
      children: Vec::new(),
    }
  }

  pub fn open(mut self, open: bool) -> Self {
    self.open = open;
    self
  }

  pub fn on_toggle(mut self, on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
    self.on_toggle = Some(Rc::new(on_toggle));
    self
  }
}

impl gpui::ParentElement for Collapsible {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

impl RenderOnce for Collapsible {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let (ring, hover) = (palette.focus_ring, palette.surface_hover);
    let open = self.open;
    let on_toggle = self.on_toggle;
    let header = gpui_base::Button::new("header")
      .aria_expanded(open)
      .when_some(on_toggle, |this, on_toggle| {
        this.on_click(move |_, window, cx| on_toggle(&!open, window, cx))
      })
      .w_full()
      .flex()
      .items_center()
      .justify_start()
      .gap(Space::Small200.px())
      .px(Space::Small200.px())
      .py(Space::Small400.px())
      .rounded(Radius::Base.px())
      .hover(move |style| style.bg(hover))
      .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
      .text_size(TextSize::Base.px())
      .font_weight(FontWeight::MEDIUM)
      .text_color(palette.text)
      .child(
        icon(if open {
          IconName::ChevronDown
        } else {
          IconName::ChevronRight
        })
        .size(IconSize::Small)
        .color(palette.text_secondary),
      )
      .child(readable_once("label", self.label));
    div().id(self.id).flex().flex_col().child(
      gpui_base::Collapsible::new()
        .open(open)
        .flex()
        .flex_col()
        .gap(Space::Small200.px())
        .child(header)
        .content(
          div()
            .flex()
            .flex_col()
            .gap(Space::Small200.px())
            .pl(Space::Large300.px())
            .pb(Space::Small200.px())
            .children(self.children),
        ),
    )
  }
}
