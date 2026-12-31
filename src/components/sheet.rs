//! Sheet: a panel that slides over the side of the window, for a task beside the screen.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString, Window,
  deferred, div, prelude::*, px,
};
use gpui_base::TestSupportExt as _;

use crate::components::focus::{focus_ring, hold_focus};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Space, TextSize};

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A full-height panel on the right over a dimmed backdrop, with a title, its children and a row
/// of actions at the bottom. Like [`crate::Modal`], the app owns whether it is open: Escape, a
/// press on the backdrop and the close button call [`Sheet::on_close`]. While it is open, Tab
/// stays inside it.
#[derive(IntoElement)]
pub struct Sheet {
  id: ElementId,
  open: bool,
  title: SharedString,
  actions: Vec<AnyElement>,
  on_close: Option<CloseHandler>,
  children: Vec<AnyElement>,
}

impl Sheet {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      open: false,
      title: SharedString::default(),
      actions: Vec::new(),
      on_close: None,
      children: Vec::new(),
    }
  }

  pub fn open(mut self, open: bool) -> Self {
    self.open = open;
    self
  }

  /// What the sheet is about. Assistive technology names the sheet by it.
  pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    self.title = title.into();
    self
  }

  /// The buttons at the bottom: put the main one last.
  pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
    self.actions = actions
      .into_iter()
      .map(IntoElement::into_any_element)
      .collect();
    self
  }

  pub fn on_close(mut self, on_close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_close = Some(Rc::new(on_close));
    self
  }
}

impl gpui::ParentElement for Sheet {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

impl RenderOnce for Sheet {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let focus = hold_focus((self.id.clone(), "sheet").into(), self.open, window, cx);
    if !self.open {
      return div().into_any_element();
    }
    let palette = *Theme::palette(cx);
    let on_close = self.on_close.unwrap_or_else(|| Rc::new(|_, _| {}));
    let (ring, hover) = (palette.focus_ring, palette.surface_hover);
    let close_button = {
      let on_close = on_close.clone();
      gpui_base::Button::new("close")
        .accessibility_label("Close")
        .on_click(move |_, window, cx| on_close(window, cx))
        .flex_none()
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(crate::tokens::Radius::Base.px())
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
        .child(
          icon(IconName::Close)
            .size(IconSize::Base)
            .color(palette.text_secondary),
        )
    };
    let panel = div()
      .id(self.id)
      .test_support()
      .role(Role::Dialog)
      .aria_label(self.title.clone())
      .absolute()
      .top_0()
      .right_0()
      .h_full()
      .w(px(420.0))
      .max_w_full()
      .flex()
      .flex_col()
      .bg(palette.surface)
      .border_l_1()
      .border_color(palette.border)
      .text_color(palette.text)
      .occlude()
      .shadow(vec![gpui::BoxShadow {
        color: gpui::black().opacity(0.24),
        offset: gpui::point(px(-8.0), px(0.0)),
        blur_radius: px(32.0),
        spread_radius: px(-8.0),
        inset: false,
      }])
      .child(
        div()
          .flex()
          .items_center()
          .justify_between()
          .gap(Space::Base.px())
          .pl(Space::Large200.px())
          .pr(Space::Base.px())
          .py(Space::Base.px())
          .border_b_1()
          .border_color(palette.border)
          .child(
            div()
              .text_size(TextSize::Large.px())
              .line_height(TextSize::Large.line_height())
              .font_weight(FontWeight::SEMIBOLD)
              .child(readable_once("title", self.title)),
          )
          .child(close_button),
      )
      .child(
        div()
          .id("body")
          .flex_1()
          .min_h_0()
          .overflow_y_scroll()
          .flex()
          .flex_col()
          .gap(Space::Base.px())
          .p(Space::Large200.px())
          .text_size(TextSize::Base.px())
          .children(self.children),
      )
      .when(!self.actions.is_empty(), |this| {
        this.child(
          div()
            .flex()
            .justify_end()
            .gap(Space::Small200.px())
            .px(Space::Large200.px())
            .py(Space::Base.px())
            .border_t_1()
            .border_color(palette.border)
            .children(self.actions),
        )
      });
    let request = on_close.clone();
    // Under gpui-base's popups, so a select or a menu inside the sheet opens over it, and over
    // the modal it may be inside.
    deferred(
      gpui_base::Sheet::new(cx)
        .focus_handle(focus)
        .request_close(move |window, cx| {
          // gpui-base lets Escape go on to the panels under this one; only this one closes.
          cx.stop_propagation();
          request(window, cx)
        })
        .overlay(div().absolute().inset_0().bg(gpui::black().opacity(0.45)))
        .surface(panel),
    )
    .priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY / 2))
    .into_any_element()
  }
}
