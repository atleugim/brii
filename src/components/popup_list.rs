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
  focus: &FocusHandle,
  scroll: &ScrollHandle,
  cx: &App,
) -> gpui::Stateful<gpui::Div> {
  let palette = Theme::palette(cx);
  div()
    .id(id)
    .track_focus(focus)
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

/// The focus handles of a list's rows, and one for the list itself.
pub(crate) struct Rows {
  pub handles: Rc<Vec<FocusHandle>>,
  /// Takes focus when the focused row goes and no other can be picked, so Escape still reaches
  /// the popup.
  pub surface: FocusHandle,
}

struct RowState {
  keys: Vec<SharedString>,
  handles: Rc<Vec<FocusHandle>>,
  surface: FocusHandle,
}

/// One focus handle per row of the list `id`, kept across frames, so the arrow keys can move
/// between rows and the list can open on the right one. `keys` names each row, and `enabled`
/// says which can be picked. A row keeps its handle by its key when rows come and go; if the
/// focused row goes, the last row left that can be picked takes focus; with none to pick, the
/// list itself does. `scroll` keeps the focused row in view as rows move.
pub(crate) fn row_focus(
  id: &ElementId,
  keys: Vec<SharedString>,
  enabled: &[bool],
  scroll: &ScrollHandle,
  window: &mut Window,
  cx: &mut App,
) -> Rows {
  let state = window.use_keyed_state((id.clone(), "rows"), cx, |_, cx| RowState {
    keys: Vec::new(),
    handles: Rc::default(),
    surface: cx.focus_handle(),
  });
  if state.read(cx).keys != keys {
    let (old_keys, old) = {
      let state = state.read(cx);
      (state.keys.clone(), state.handles.clone())
    };
    let mut kept = vec![false; old.len()];
    let handles: Vec<FocusHandle> = keys
      .iter()
      .map(|key| {
        let found = (0..old.len()).find(|&at| !kept[at] && old_keys[at] == *key);
        match found {
          Some(at) => {
            kept[at] = true;
            old[at].clone()
          }
          None => cx.focus_handle(),
        }
      })
      .collect();
    let lost_focus = old
      .iter()
      .zip(&kept)
      .any(|(handle, kept)| !kept && handle.is_focused(window));
    // GPUI does not scroll to focus, so a kept row that moved is revealed at its new place. One
    // that stayed put is left alone, as the person may have scrolled away from it.
    let focused =
      |handles: &[FocusHandle]| handles.iter().position(|handle| handle.is_focused(window));
    if let Some(at) = focused(&handles)
      && focused(&old) != Some(at)
    {
      scroll.scroll_to_item(at);
    }
    if lost_focus {
      match enabled.iter().rposition(|enabled| *enabled) {
        Some(last) => {
          handles[last].focus(window, cx);
          scroll.scroll_to_item(last);
        }
        None => state.read(cx).surface.clone().focus(window, cx),
      }
    }
    state.update(cx, |state, _| {
      state.keys = keys;
      state.handles = Rc::new(handles);
    });
  }
  let state = state.read(cx);
  Rows {
    handles: state.handles.clone(),
    surface: state.surface.clone(),
  }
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
