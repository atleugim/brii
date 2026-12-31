//! Toast: a short note that something happened, which goes away on its own.

use std::time::Duration;

use gpui::{
  App, Context, FontWeight, IntoElement, Render, Role, SharedString, Window, anchored, deferred,
  div, point, prelude::*, px,
};
use gpui_base::{Root, RootPlugin, TestSupportExt as _};

use crate::components::focus::focus_ring;
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize, Tone};

const DEFAULT_DURATION: Duration = Duration::from_secs(5);
/// The most toasts shown at once; older ones go first.
const MAX_SHOWN: usize = 3;

/// What a toast says. Show one with [`toast`].
#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
  message: SharedString,
  tone: Tone,
  duration: Duration,
}

impl Toast {
  pub fn new(message: impl Into<SharedString>) -> Self {
    Self {
      message: message.into(),
      tone: Tone::Neutral,
      duration: DEFAULT_DURATION,
    }
  }

  /// [`Tone::Critical`] for something that failed; it is announced at once.
  pub fn tone(mut self, tone: Tone) -> Self {
    self.tone = tone;
    self
  }

  /// How long it stays, five seconds unless set.
  pub fn duration(mut self, duration: Duration) -> Self {
    self.duration = duration;
    self
  }
}

/// Shows `toast` at the bottom of the window, over everything, until its time is up or the
/// person closes it. The window's root must be gpui-base's `Root`, as brii's setup makes it.
pub fn toast(toast: Toast, window: &mut Window, cx: &mut App) {
  let Some(toasts) = Root::read(window, cx).plugin::<Toasts>() else {
    return;
  };
  toasts.update(cx, |toasts, cx| toasts.push(toast, cx));
}

/// The toasts of one window: the layer Root draws them on.
pub(crate) struct Toasts {
  next_id: u64,
  shown: Vec<(u64, Toast)>,
}

impl Toasts {
  pub(crate) fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
    Self {
      next_id: 0,
      shown: Vec::new(),
    }
  }

  fn push(&mut self, toast: Toast, cx: &mut Context<Self>) {
    let id = self.next_id;
    self.next_id += 1;
    let duration = toast.duration;
    self.shown.push((id, toast));
    if self.shown.len() > MAX_SHOWN {
      self.shown.remove(0);
    }
    cx.spawn(async move |this, cx| {
      cx.background_executor().timer(duration).await;
      _ = this.update(cx, |this, cx| this.dismiss(id, cx));
    })
    .detach();
    cx.notify();
  }

  fn dismiss(&mut self, id: u64, cx: &mut Context<Self>) {
    self.shown.retain(|(shown, _)| *shown != id);
    cx.notify();
  }
}

impl RootPlugin for Toasts {
  fn has_open_layers(&self, _cx: &App) -> bool {
    !self.shown.is_empty()
  }
}

impl Render for Toasts {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let items = self.shown.iter().map(|(id, toast)| {
      let id = *id;
      let critical = toast.tone == Tone::Critical;
      let ring = palette.focus_ring;
      let (background, text) = match toast.tone {
        Tone::Neutral => (palette.text, palette.background),
        tone => {
          let colors = palette.tone(tone);
          (colors.fill, colors.on_fill)
        }
      };
      let hover = text.opacity(0.12);
      div()
        .id(("brii-toast", id))
        .test_support()
        .role(if critical { Role::Alert } else { Role::Status })
        // A press on the toast stays on it, not on what it covers; scrolling still reaches that.
        .block_mouse_except_scroll()
        // A press leaves focus where it was, in a modal under the toast say, so removing the
        // toast does not leave the window with no focus.
        .capture_any_mouse_down(|_, window, _| window.prevent_default())
        .aria_label(toast.message.clone())
        .flex()
        .items_center()
        .gap(Space::Small200.px())
        .min_w(px(240.0))
        .max_w(px(420.0))
        .pl(Space::Base.px())
        .pr(Space::Small200.px())
        .py(Space::Small200.px())
        .rounded(Radius::Large.px())
        .bg(background)
        .text_color(text)
        .text_size(TextSize::Base.px())
        .font_weight(FontWeight::MEDIUM)
        .shadow(vec![gpui::BoxShadow {
          color: gpui::black().opacity(0.2),
          offset: gpui::point(px(0.0), px(6.0)),
          blur_radius: px(18.0),
          spread_radius: px(-4.0),
          inset: false,
        }])
        .child(
          div()
            .flex_1()
            .child(readable_once("message", toast.message.clone())),
        )
        .child(
          gpui_base::Button::new("close")
            .accessibility_label("Dismiss")
            .on_click(cx.listener(move |this, _, _, cx| this.dismiss(id, cx)))
            .flex_none()
            .size(px(24.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(Radius::Base.px())
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
            .child(icon(IconName::Close).size(IconSize::Small).color(text)),
        )
    });
    // Deferred at the top priority, so toasts show over an open modal and its backdrop too.
    let viewport = window.viewport_size();
    deferred(
      anchored().position(point(px(0.0), px(0.0))).child(
        div()
          .w(viewport.width)
          .h(viewport.height)
          .flex()
          .flex_col()
          .justify_end()
          .items_center()
          .gap(Space::Small200.px())
          .pb(Space::Large300.px())
          .children(items),
      ),
    )
    .priority(gpui_base::TOP_PRIORITY)
  }
}
