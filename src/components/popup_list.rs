//! The surface and the rows a menu and a select open: shared so they look the same.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ClickEvent, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, Role,
  ScrollHandle, SharedString, Window, div, prelude::*, px,
};

use crate::components::focus::DISABLED_OPACITY;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::{Palette, Theme};
use crate::tokens::{Radius, Space, TextSize};

const ROW_HEIGHT: f32 = 28.0;
const MIN_WIDTH: f32 = 180.0;
/// The tallest a list is before it scrolls.
const MAX_HEIGHT: f32 = 320.0;

/// The panel the rows sit in, floating over the window.
pub(crate) fn surface(
  id: impl Into<ElementId>,
  scroll: &ScrollHandle,
  cx: &App,
) -> gpui::Stateful<gpui::Div> {
  let palette = Theme::palette(cx);
  div()
    .id(id)
    .track_scroll(scroll)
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

/// One focus handle per row of the list `id`, one row per entry of `enabled`, kept across frames,
/// so the arrow keys can move between rows and the list can open on the right one. A row keeps
/// its handle when rows are added or taken away; if the focused row goes, the last row left that
/// `enabled` allows takes focus.
pub(crate) fn row_focus(
  id: &ElementId,
  enabled: &[bool],
  window: &mut Window,
  cx: &mut App,
) -> Rc<Vec<FocusHandle>> {
  let len = enabled.len();
  let state = window.use_keyed_state((id.clone(), "rows"), cx, |_, _| {
    Rc::new(Vec::<FocusHandle>::new())
  });
  let old = state.read(cx).clone();
  if old.len() != len {
    let mut handles: Vec<_> = old.iter().take(len).cloned().collect();
    handles.extend((old.len()..len).map(|_| cx.focus_handle()));
    let lost_focus = old[handles.len().min(old.len())..]
      .iter()
      .any(|handle| handle.is_focused(window));
    if lost_focus && let Some(last) = enabled.iter().rposition(|enabled| *enabled) {
      handles[last].focus(window, cx);
    }
    state.update(cx, |state, _| *state = Rc::new(handles));
  }
  state.read(cx).clone()
}

/// What scrolls the list `id`, kept across frames, so the row the keyboard reaches is in view.
pub(crate) fn list_scroll(id: &ElementId, window: &mut Window, cx: &mut App) -> ScrollHandle {
  window
    .use_keyed_state((id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
    .read(cx)
    .clone()
}

/// Moves focus between the rows that `enabled` allows: Up and Down step, wrapping at the ends,
/// and Home and End jump to the first and the last. `scroll` brings the row into view; the rows
/// must be the list's children, in order.
pub(crate) fn arrow_keys(
  handles: Rc<Vec<FocusHandle>>,
  enabled: Vec<bool>,
  scroll: ScrollHandle,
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
      scroll.scroll_to_item(target);
    }
    cx.stop_propagation();
  }
}

/// Keeps Enter and Space from opening `popover` while `disabled`: a trigger that was focused when
/// it was disabled keeps focus. The popover itself must also be held shut, with `open(false)`, to
/// close a list that was open.
pub(crate) fn guard(disabled: bool, popover: impl IntoElement) -> gpui::Div {
  div()
    .when(disabled, |this| {
      this.capture_action(|_: &gpui_base::actions::Confirm, _, cx| cx.stop_propagation())
    })
    .child(popover)
}

pub(crate) fn separator(palette: &Palette) -> AnyElement {
  div()
    .my(Space::Small400.px())
    .mx(Space::Small400.px())
    .h(px(1.0))
    .bg(palette.border)
    .into_any_element()
}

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
