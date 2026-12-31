//! How a control shows that the keyboard is on it, and how panels hand focus around.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
  App, Bounds, BoxShadow, ElementId, FocusHandle, Hsla, IntoElement, ParentElement as _, Pixels,
  Point, Styled as _, Window, canvas, div, point, px,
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

/// The panels open now, oldest first, so one that closes can leave focus in the one under it.
#[derive(Default)]
/// Held weakly: a panel that goes away without closing, with its window say, drops out.
struct OpenPanels(Vec<gpui::WeakFocusHandle>);

impl gpui::Global for OpenPanels {}

struct HeldFocus {
  focus: FocusHandle,
  was_open: bool,
  before: Option<FocusHandle>,
}

/// The focus handle of a panel over the window, such as a modal, kept under `key`. When `open`
/// turns true it takes focus, remembering what had it; when it turns false it gives focus back,
/// if the panel still has it, to what had it, or to the panel still open under it when what had
/// it is behind that panel.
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
    let panels = &mut cx.default_global::<OpenPanels>().0;
    panels.retain(|panel| *panel != focus && panel.upgrade().is_some());
    if open {
      panels.push(focus.downgrade());
    }
    let focus = focus.clone();
    window.defer(cx, move |window, cx| {
      if open {
        focus.focus(window, cx);
        return;
      }
      if !owns_focus {
        return;
      }
      let under = cx
        .default_global::<OpenPanels>()
        .0
        .iter()
        .rev()
        .filter_map(|panel| panel.upgrade())
        .find(|panel| panel.is_rendered(window));
      let before = restore.filter(|before| before.is_rendered(window));
      match (before, under) {
        (Some(before), Some(under)) if !under.contains(&before, window) => under.focus(window, cx),
        (Some(before), _) => before.focus(window, cx),
        (None, Some(under)) => under.focus(window, cx),
        (None, None) => {}
      }
    });
  }
  focus
}

/// The key context of a picker's panel. Enter there belongs to the panel's controls, a day or a
/// swatch, not to the picker or a modal around it: `init` unbinds it for this context.
pub(crate) const PICKER_PANEL: &str = "BriiPickerPanel";

/// Where a panel's trigger was last drawn, so a press on it is not read as a press outside the
/// panel: the trigger toggles the panel itself.
#[derive(Clone, Default)]
pub(crate) struct TriggerArea(Rc<Cell<Bounds<Pixels>>>);

impl TriggerArea {
  /// The trigger in a frame of its own size, which records where it is: its border included.
  pub(crate) fn around(&self, trigger: impl IntoElement) -> gpui::Div {
    let area = self.0.clone();
    div().relative().flex().flex_col().child(trigger).child(
      canvas(move |bounds, _, _| area.set(bounds), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
  }

  pub(crate) fn contains(&self, position: Point<Pixels>) -> bool {
    self.0.get().contains(&position)
  }
}
