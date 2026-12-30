//! The surface and the rows a menu and a select open: shared so they look the same.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ClickEvent, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, Role,
  SharedString, Window, div, prelude::*, px,
};

use crate::components::focus::DISABLED_OPACITY;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::{Palette, Theme};
use crate::tokens::{Radius, Space, TextSize};

/// The height of a row.
const ROW_HEIGHT: f32 = 28.0;
/// The narrowest a list is.
const MIN_WIDTH: f32 = 180.0;
/// The tallest a list is before it scrolls.
const MAX_HEIGHT: f32 = 320.0;

/// The panel the rows sit in, floating over the window.
pub(crate) fn surface(id: impl Into<ElementId>, cx: &App) -> gpui::Stateful<gpui::Div> {
  let palette = Theme::palette(cx);
  div()
    .id(id)
    .flex()
    .flex_col()
    .min_w(px(MIN_WIDTH))
    .max_h(px(MAX_HEIGHT))
    .overflow_y_scroll()
    .p(Space::Small400.px())
    .mt(Space::Small400.px())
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
}

/// One focus handle per row of the list `id`, kept across frames, so the arrow keys can move
/// between rows and the list can open on the right one.
pub(crate) fn row_focus(
  id: &ElementId,
  len: usize,
  window: &mut Window,
  cx: &mut App,
) -> Rc<Vec<FocusHandle>> {
  let state = window.use_keyed_state((id.clone(), "rows"), cx, |_, _| {
    Rc::new(Vec::<FocusHandle>::new())
  });
  if state.read(cx).len() != len {
    let handles = Rc::new((0..len).map(|_| cx.focus_handle()).collect::<Vec<_>>());
    state.update(cx, |state, _| *state = handles);
  }
  state.read(cx).clone()
}

/// Moves focus between the rows that `enabled` allows: Up and Down step, wrapping at the ends,
/// and Home and End jump to the first and the last.
pub(crate) fn arrow_keys(
  handles: Rc<Vec<FocusHandle>>,
  enabled: Vec<bool>,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
  move |event, window, cx| {
    if event.keystroke.modifiers.modified() {
      return;
    }
    let len = handles.len();
    let usable = |index: &usize| enabled.get(*index).copied().unwrap_or(false);
    let current = handles.iter().position(|handle| handle.is_focused(window));
    let target = match (event.keystroke.key.as_str(), current) {
      ("down", Some(at)) => (at + 1..len).chain(0..=at).find(usable),
      ("up", Some(at)) => (0..at).rev().chain((at..len).rev()).find(usable),
      ("down" | "home", None) | ("home", Some(_)) => (0..len).find(usable),
      ("up" | "end", None) | ("end", Some(_)) => (0..len).rev().find(usable),
      _ => return,
    };
    if let Some(target) = target {
      handles[target].focus(window, cx);
    }
    cx.stop_propagation();
  }
}

/// A line between two groups of rows.
pub(crate) fn separator(palette: &Palette) -> AnyElement {
  div()
    .my(Space::Small400.px())
    .mx(Space::Small400.px())
    .h(px(1.0))
    .bg(palette.border)
    .into_any_element()
}

/// What a row runs when it is picked.
pub(crate) type RowHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One row: an optional leading icon, the label, and something at the end.
pub(crate) struct Row {
  pub id: ElementId,
  pub role: Role,
  pub label: SharedString,
  pub icon: Option<IconName>,
  pub color: Option<Hsla>,
  pub trailing: Option<AnyElement>,
  pub selected: bool,
  pub disabled: bool,
  pub focus: FocusHandle,
  pub on_click: RowHandler,
}

impl Row {
  pub(crate) fn render(self, palette: &Palette) -> AnyElement {
    let text = self.color.unwrap_or(palette.text);
    let hover = palette.surface_hover;
    let focus = palette.surface_active;
    gpui_base::Button::new(self.id)
      .role(self.role)
      .accessibility_label(self.label.clone())
      .track_focus(&self.focus)
      .disabled(self.disabled)
      .on_click(self.on_click)
      .w_full()
      .h(px(ROW_HEIGHT))
      .px(Space::Small200.px())
      .gap(Space::Small200.px())
      .justify_start()
      .rounded(Radius::Base.px())
      .text_size(TextSize::Base.px())
      .text_color(text)
      .hover(move |style| style.bg(hover))
      .focus_visible(move |style| style.bg(focus))
      .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY)))
      .when(self.selected, |this| this.aria_selected(true))
      .when_some(self.icon, |this, name| {
        this.child(icon(name).size(IconSize::Small).color(text))
      })
      .child(div().flex_1().truncate().child(self.label))
      .children(self.trailing)
      .into_any_element()
  }
}
