//! How a control shows that the keyboard is on it, and how panels hand focus around.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
  App, Bounds, BoxShadow, ElementId, FocusHandle, Hsla, IntoElement, Pixels, Point, Styled as _,
  Window, canvas, point, px,
};

pub(crate) const RING_WIDTH: f32 = 2.0;
pub(crate) const DISABLED_OPACITY: f32 = 0.5;

/// The ring around a focused control: a shadow, so showing it moves nothing.
pub(crate) fn focus_ring(color: Hsla) -> BoxShadow {
  BoxShadow {
    color,
    offset: point(px(0.0), px(0.0)),
    blur_radius: px(0.0),
    spread_radius: px(RING_WIDTH),
    inset: false,
  }
}

struct HeldFocus {
  focus: FocusHandle,
  was_open: bool,
  before: Option<FocusHandle>,
}

/// The focus handle of a panel over the window, such as a modal, kept under `key`. When `open`
/// turns true it takes focus, remembering what had it; when it turns false it gives focus back,
/// if the panel still has it and what had it is still on screen.
pub(crate) fn hold_focus(
  key: ElementId,
  open: bool,
  window: &mut Window,
  cx: &mut App,
) -> FocusHandle {
  let state = window.use_keyed_state(key, cx, |_, cx| HeldFocus {
    focus: cx.focus_handle(),
    was_open: false,
    before: None,
  });
  let (focus, was_open) = {
    let state = state.read(cx);
    (state.focus.clone(), state.was_open)
  };
  if open != was_open {
    let before = if open { window.focused(cx) } else { None };
    // Focus goes back only from a panel that still has it: if another panel took it, it stays.
    let owns_focus = focus.contains_focused(window, cx) || window.focused(cx).is_none();
    let restore = state.update(cx, |state, _| {
      state.was_open = open;
      if open {
        state.before = before;
        None
      } else {
        state.before.take()
      }
    });
    let focus = focus.clone();
    window.defer(cx, move |window, cx| {
      if open {
        focus.focus(window, cx);
      } else if owns_focus
        && let Some(before) = restore
        && before.is_rendered(window)
      {
        before.focus(window, cx);
      }
    });
  }
  focus
}

/// Where a panel's trigger was last drawn, so a press on it is not read as a press outside the
/// panel: the trigger toggles the panel itself.
#[derive(Clone, Default)]
pub(crate) struct TriggerArea(Rc<Cell<Bounds<Pixels>>>);

impl TriggerArea {
  /// An empty child, laid over the trigger, that records where the trigger is.
  pub(crate) fn marker(&self) -> impl IntoElement {
    let area = self.0.clone();
    canvas(move |bounds, _, _| area.set(bounds), |_, _, _, _| {})
      .absolute()
      .size_full()
  }

  pub(crate) fn contains(&self, position: Point<Pixels>) -> bool {
    self.0.get().contains(&position)
  }
}
