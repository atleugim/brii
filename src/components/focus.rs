//! How a control shows that the keyboard is on it.

use gpui::{BoxShadow, Hsla, point, px};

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
