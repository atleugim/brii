//! Page and Layout: the frame of a screen, its title and actions, and the columns under them.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div,
  prelude::*, px,
};

use crate::components::focus::focus_ring;
use crate::components::text::{readable_heading, readable_once};
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type BackHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A screen: a header with an optional back button, the title and subtitle, and the actions on
/// the right, then its children in a column. It keeps to a readable width unless
/// [`Page::full_width`].
///
/// ```ignore
/// Page::new("order").title("Order #1001").back(|_, _| {})
///   .actions([Button::new("refund", "Refund"), Button::new("fulfil", "Fulfil").variant(ButtonVariant::Primary)])
///   .child(Layout::new("columns").section(card()).aside(card()))
/// ```
#[derive(IntoElement)]
pub struct Page {
  id: ElementId,
  title: SharedString,
  subtitle: Option<SharedString>,
  back: Option<BackHandler>,
  actions: Vec<AnyElement>,
  full_width: bool,
  children: Vec<AnyElement>,
}

impl Page {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      title: SharedString::default(),
      subtitle: None,
      back: None,
      actions: Vec::new(),
      full_width: false,
      children: Vec::new(),
    }
  }

  pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    self.title = title.into();
    self
  }

  pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
    self.subtitle = Some(subtitle.into());
    self
  }

  /// Shows a back button before the title, which calls this.
  pub fn back(mut self, back: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.back = Some(Rc::new(back));
    self
  }

  /// The buttons on the right of the header: put the main one last.
  pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
    self.actions = actions
      .into_iter()
      .map(IntoElement::into_any_element)
      .collect();
    self
  }

  pub fn full_width(mut self, full_width: bool) -> Self {
    self.full_width = full_width;
    self
  }
}

impl gpui::ParentElement for Page {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

impl RenderOnce for Page {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let back = self.back.map(|back| {
      let (ring, hover) = (palette.focus_ring, palette.surface_hover);
      gpui_base::Button::new("back")
        .accessibility_label("Back")
        .on_click(move |_, window, cx| back(window, cx))
        .flex_none()
        .size(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(Radius::Base.px())
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
        .child(
          icon(IconName::ArrowLeft)
            .size(IconSize::Base)
            .color(palette.text),
        )
    });
    let titles = div()
      .flex_1()
      .min_w_0()
      .flex()
      .flex_col()
      .child(
        div()
          .text_size(TextSize::XLarge.px())
          .line_height(TextSize::XLarge.line_height())
          .font_weight(FontWeight::BOLD)
          .text_color(palette.text)
          .child(readable_heading("title", self.title)),
      )
      .children(self.subtitle.map(|subtitle| {
        div()
          .text_size(TextSize::Base.px())
          .text_color(palette.text_secondary)
          .child(readable_once("subtitle", subtitle))
      }));
    div()
      .id(self.id)
      .w_full()
      .when(!self.full_width, |this| this.max_w(px(1000.0)))
      .mx_auto()
      .flex()
      .flex_col()
      .gap(Space::Large200.px())
      .p(Space::Large300.px())
      .child(
        div()
          .flex()
          .flex_wrap()
          .items_center()
          .gap(Space::Base.px())
          .children(back)
          .child(titles)
          .when(!self.actions.is_empty(), |this| {
            this.child(
              div()
                .flex()
                .gap(Space::Small200.px())
                .children(self.actions),
            )
          }),
      )
      .children(self.children)
  }
}

/// Columns for the body of a [`Page`]: wide sections for the main content and narrow asides for
/// what supports it. They wrap into one column when the window is too narrow for both.
#[derive(IntoElement)]
pub struct Layout {
  id: ElementId,
  sections: Vec<AnyElement>,
  asides: Vec<AnyElement>,
}

impl Layout {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      sections: Vec::new(),
      asides: Vec::new(),
    }
  }

  /// Main content, in the wide column.
  pub fn section(mut self, section: impl IntoElement) -> Self {
    self.sections.push(section.into_any_element());
    self
  }

  /// Supporting content, in the narrow column.
  pub fn aside(mut self, aside: impl IntoElement) -> Self {
    self.asides.push(aside.into_any_element());
    self
  }
}

impl RenderOnce for Layout {
  fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let column = |grow: f32, min: f32, children: Vec<AnyElement>| {
      // The basis decides when the columns wrap; with no minimum, a column still fits a narrow
      // window once it is alone on its row.
      let mut column = div()
        .flex_basis(px(min))
        .min_w_0()
        .flex()
        .flex_col()
        .gap(Space::Large100.px())
        .children(children);
      column.style().flex_grow = Some(grow);
      column
    };
    div()
      .id(self.id)
      .flex()
      .flex_wrap()
      .items_start()
      .gap(Space::Large100.px())
      .when(!self.sections.is_empty(), |this| {
        this.child(column(2.0, 360.0, self.sections))
      })
      .when(!self.asides.is_empty(), |this| {
        this.child(column(1.0, 240.0, self.asides))
      })
  }
}
