//! Spinner: something is loading and how long it takes is unknown.

use std::time::Duration;

use gpui::{
  Animation, AnimationExt as _, App, ElementId, IntoElement, RenderOnce, Role, SharedString,
  Transformation, Window, div, percentage, prelude::*, svg,
};

use gpui_base::TestSupportExt as _;

use crate::icons::{IconName, IconSize};
use crate::theme::Theme;

/// A turning ring. With reduced motion it holds still. Assistive technology hears its label,
/// "Loading" unless given another.
#[derive(IntoElement)]
pub struct Spinner {
  id: ElementId,
  size: IconSize,
  label: SharedString,
}

impl Spinner {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      size: IconSize::Base,
      label: "Loading".into(),
    }
  }

  pub fn size(mut self, size: IconSize) -> Self {
    self.size = size;
    self
  }

  /// What is loading, such as "Loading orders".
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = label.into();
    self
  }
}

impl RenderOnce for Spinner {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let ring = svg()
      .path(IconName::Loader.path())
      .size(self.size.px())
      .text_color(Theme::palette(cx).text_secondary);
    let ring = if cx.reduce_motion() {
      ring.into_any_element()
    } else {
      ring
        .with_animation(
          (self.id.clone(), "turn"),
          Animation::new(Duration::from_millis(900)).repeat(),
          |ring, delta| ring.with_transformation(Transformation::rotate(percentage(delta))),
        )
        .into_any_element()
    };
    div()
      .id(self.id)
      // Observed by id, as gpui-base's own controls are, so UI tests can find it.
      .test_support()
      .flex_none()
      .role(Role::ProgressIndicator)
      .aria_label(self.label)
      .child(ring)
  }
}
