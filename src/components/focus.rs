//! How a control shows that the keyboard is on it.

use gpui::{App, BoxShadow, ElementId, FocusHandle, Hsla, Window, point, px};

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
/// if that is still on screen.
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
      } else if let Some(before) = restore
        && before.is_rendered(window)
      {
        before.focus(window, cx);
      }
    });
  }
  focus
}
