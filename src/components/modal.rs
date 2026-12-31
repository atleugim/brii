//! Modal: a panel over the screen that asks for a decision or a short task before going back.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, FocusHandle, FontWeight, IntoElement, RenderOnce, SharedString,
  Window, div, prelude::*, px,
};
use gpui_base::{Dialog, DialogPopup};

use crate::components::focus::focus_ring;
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// How wide a [`Modal`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModalSize {
  /// A question with a sentence or two.
  Small,
  #[default]
  Base,
  /// A form or a longer task.
  Large,
}

impl ModalSize {
  fn width(self) -> f32 {
    match self {
      Self::Small => 380.0,
      Self::Base => 520.0,
      Self::Large => 720.0,
    }
  }
}

/// A panel in the middle of the window over a dimmed backdrop, with a title, its children and a
/// row of actions. The app owns whether it is open: Escape, a press on the backdrop and the close
/// button call [`Modal::on_close`], and the app then stops showing it. While it is open, Tab stays
/// inside it; it takes focus when it opens and gives it back when it closes.
///
/// ```ignore
/// Modal::new("delete").open(self.deleting).title("Delete the file?")
///   .child(paragraph("You can't undo this."))
///   .actions([Button::new("cancel", "Cancel"), Button::new("confirm", "Delete").tone(Tone::Critical)])
///   .on_close(|_, _| {})
/// ```
#[derive(IntoElement)]
pub struct Modal {
  id: ElementId,
  open: bool,
  title: SharedString,
  size: ModalSize,
  actions: Vec<AnyElement>,
  on_close: Option<CloseHandler>,
  children: Vec<AnyElement>,
}

impl Modal {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      open: false,
      title: SharedString::default(),
      size: ModalSize::Base,
      actions: Vec::new(),
      on_close: None,
      children: Vec::new(),
    }
  }

  pub fn open(mut self, open: bool) -> Self {
    self.open = open;
    self
  }

  /// What the modal is about, at its top. Assistive technology names the modal by it.
  pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    self.title = title.into();
    self
  }

  pub fn size(mut self, size: ModalSize) -> Self {
    self.size = size;
    self
  }

  /// The buttons at the bottom, right to left in importance: put the main one last.
  pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
    self.actions = actions
      .into_iter()
      .map(IntoElement::into_any_element)
      .collect();
    self
  }

  /// Called when the person asks to close the modal without one of its actions.
  pub fn on_close(mut self, on_close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_close = Some(Rc::new(on_close));
    self
  }
}

impl gpui::ParentElement for Modal {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

/// What the modal keeps between frames: the handle it takes focus with, whether it was open
/// last frame, and what had focus before it opened.
struct ModalState {
  focus: FocusHandle,
  was_open: bool,
  before: Option<FocusHandle>,
}

impl RenderOnce for Modal {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let state = window.use_keyed_state((self.id.clone(), "modal"), cx, |_, cx| ModalState {
      focus: cx.focus_handle(),
      was_open: false,
      before: None,
    });
    let (focus, was_open) = {
      let state = state.read(cx);
      (state.focus.clone(), state.was_open)
    };
    if self.open != was_open {
      let before = if self.open { window.focused(cx) } else { None };
      let restore = state.update(cx, |state, _| {
        state.was_open = self.open;
        if self.open {
          state.before = before;
          None
        } else {
          state.before.take()
        }
      });
      let focus = focus.clone();
      let opening = self.open;
      window.defer(cx, move |window, cx| {
        if opening {
          focus.focus(window, cx);
        } else if let Some(before) = restore
          && before.is_rendered(window)
        {
          before.focus(window, cx);
        }
      });
    }

    let on_close = self.on_close.clone();
    let close_button = self.on_close.clone().map(|on_close| {
      let (ring, hover) = (palette.focus_ring, palette.surface_hover);
      gpui_base::Button::new("close")
        .accessibility_label("Close")
        .on_click(move |_, window, cx| on_close(window, cx))
        .flex_none()
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(Radius::Base.px())
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
        .child(
          icon(IconName::Close)
            .size(IconSize::Base)
            .color(palette.text_secondary),
        )
    });

    let popup = DialogPopup::new()
      .w(px(self.size.width()))
      .max_w_full()
      .flex()
      .flex_col()
      .rounded(Radius::XLarge.px())
      .border_1()
      .border_color(palette.border)
      .bg(palette.surface)
      .shadow(vec![gpui::BoxShadow {
        color: gpui::black().opacity(0.24),
        offset: gpui::point(px(0.0), px(12.0)),
        blur_radius: px(32.0),
        spread_radius: px(-8.0),
        inset: false,
      }])
      .text_color(palette.text)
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
              .child(readable_once("title", self.title.clone())),
          )
          .children(close_button),
      )
      .child(
        div()
          .flex()
          .flex_col()
          .gap(Space::Base.px())
          .p(Space::Large200.px())
          .text_size(TextSize::Base.px())
          .line_height(TextSize::Base.line_height())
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

    Dialog::new(cx)
      .focus_handle(focus)
      .open(self.open)
      .accessibility_label(self.title)
      .on_open_change(move |open, _, window, cx| {
        if !open && let Some(on_close) = &on_close {
          on_close(window, cx);
        }
      })
      // Only a close the person asks for: Enter belongs to the focused button, not the modal.
      .on_ok(|_, _, _| false)
      .backdrop(div().absolute().inset_0().bg(gpui::black().opacity(0.45)))
      .popup(popup)
  }
}
