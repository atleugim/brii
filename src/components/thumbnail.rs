//! Thumbnail: a small square picture of an item, such as a product or a file.

use gpui::{
  App, ElementId, ImageSource, IntoElement, ObjectFit, RenderOnce, Role, SharedString, Window, div,
  img, prelude::*, px,
};
use gpui_base::TestSupportExt as _;

use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::Radius;

/// How big a [`Thumbnail`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThumbnailSize {
  Small,
  #[default]
  Base,
  Large,
}

impl ThumbnailSize {
  fn px(self) -> f32 {
    match self {
      Self::Small => 32.0,
      Self::Base => 48.0,
      Self::Large => 80.0,
    }
  }
}

/// The picture cropped to a square with rounded corners and a quiet edge. Until it loads, or if
/// it can't, an image mark stands in. Assistive technology names it by its `alt`.
#[derive(IntoElement)]
pub struct Thumbnail {
  id: ElementId,
  source: Option<ImageSource>,
  alt: SharedString,
  size: ThumbnailSize,
}

impl Thumbnail {
  pub fn new(id: impl Into<ElementId>, alt: impl Into<SharedString>) -> Self {
    Self {
      id: id.into(),
      source: None,
      alt: alt.into(),
      size: ThumbnailSize::Base,
    }
  }

  pub fn source(mut self, source: impl Into<ImageSource>) -> Self {
    self.source = Some(source.into());
    self
  }

  pub fn size(mut self, size: ThumbnailSize) -> Self {
    self.size = size;
    self
  }
}

impl RenderOnce for Thumbnail {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let size = self.size.px();
    let mark_size = match self.size {
      ThumbnailSize::Small => IconSize::Small,
      ThumbnailSize::Base => IconSize::Base,
      ThumbnailSize::Large => IconSize::Large,
    };
    let mark = move || {
      div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(
          icon(IconName::Image)
            .size(mark_size)
            .color(palette.text_secondary),
        )
        .into_any_element()
    };
    div()
      .id(self.id)
      .test_support()
      .role(Role::Image)
      .aria_label(self.alt)
      .flex_none()
      .size(px(size))
      .rounded(Radius::Large.px())
      .border_1()
      .border_color(palette.border)
      .bg(palette.surface_sunken)
      .map(|this| match self.source {
        // Rounded itself: GPUI clips children to a rectangle, not to rounded corners.
        Some(source) => this.child(
          img(source)
            .size_full()
            .rounded(Radius::Large.px())
            .object_fit(ObjectFit::Cover)
            .with_loading(mark)
            .with_fallback(mark),
        ),
        None => this.child(mark()),
      })
  }
}
