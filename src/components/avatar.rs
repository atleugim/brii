//! Avatar: a person or an organization, by their picture or their initials.

use gpui::{
  App, ElementId, FontWeight, ImageSource, IntoElement, ObjectFit, RenderOnce, Role, SharedString,
  StyledImage as _, Window, div, prelude::*, px,
};
use gpui_base::{AvatarFallback, AvatarImage};

use gpui_base::TestSupportExt as _;

use crate::theme::Theme;
use crate::tokens::Radius;

/// How big an [`Avatar`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarSize {
  /// In a dense list or beside small text.
  Small,
  #[default]
  Base,
  /// In a profile or a header.
  Large,
}

impl AvatarSize {
  fn px(self) -> f32 {
    match self {
      Self::Small => 20.0,
      Self::Base => 28.0,
      Self::Large => 40.0,
    }
  }
}

/// A circle with someone's picture or, without one, the initials of their name. Assistive
/// technology hears the name.
#[derive(IntoElement)]
pub struct Avatar {
  id: ElementId,
  name: SharedString,
  source: Option<ImageSource>,
  size: AvatarSize,
}

impl Avatar {
  pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
    Self {
      id: id.into(),
      name: name.into(),
      source: None,
      size: AvatarSize::Base,
    }
  }

  /// The picture, shown in place of the initials.
  pub fn source(mut self, source: impl Into<ImageSource>) -> Self {
    self.source = Some(source.into());
    self
  }

  pub fn size(mut self, size: AvatarSize) -> Self {
    self.size = size;
    self
  }
}

/// The first letter of the first and the last word of `name`, in capitals.
pub(crate) fn initials(name: &str) -> String {
  let mut words = name.split_whitespace();
  let first = words.next().and_then(|word| word.chars().next());
  let last = words.last().and_then(|word| word.chars().next());
  first
    .into_iter()
    .chain(last)
    .flat_map(char::to_uppercase)
    .collect()
}

impl RenderOnce for Avatar {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = Theme::palette(cx);
    let size = self.size.px();
    // Each part is rounded itself: GPUI clips children to a rectangle, not to rounded corners.
    let avatar = gpui_base::Avatar::new()
      .size_full()
      .when_some(self.source, |this, source| {
        this.image(
          AvatarImage::new(source)
            .size_full()
            .rounded(Radius::Full.px())
            .object_fit(ObjectFit::Cover),
        )
      })
      .fallback(
        AvatarFallback::new()
          .size_full()
          .rounded(Radius::Full.px())
          .flex()
          .items_center()
          .justify_center()
          .bg(palette.surface_active)
          .text_color(palette.text_secondary)
          .text_size(px((size * 0.4).round()))
          .font_weight(FontWeight::SEMIBOLD)
          .child(SharedString::from(initials(&self.name))),
      );
    div()
      .id(self.id)
      // Observed by id, as gpui-base's own controls are, so UI tests can find it.
      .test_support()
      .role(Role::Image)
      .aria_label(self.name)
      .flex_none()
      .size(px(size))
      .child(avatar)
  }
}

#[cfg(test)]
mod tests {
  use super::initials;

  #[test]
  fn initials_take_the_first_and_last_words() {
    assert_eq!(initials("Ada Lovelace"), "AL");
    assert_eq!(initials("ada augusta king lovelace"), "AL");
    assert_eq!(initials("Ada"), "A");
    assert_eq!(initials("  "), "");
    assert_eq!(initials("élodie ñúñez"), "ÉÑ");
  }
}
