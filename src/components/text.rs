//! Text, Paragraph and Heading: every piece of text outside a control uses one of them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;

use gpui::{
  App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString, StyleRefinement, Styled,
  Window, div, prelude::*,
};
use gpui_base::TestSupportExt as _;

use crate::macros::apply_style;
use crate::theme::Theme;
use crate::tokens::{TextSize, Tone};

/// How much a piece of text stands out from what is around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextColor {
  /// Ordinary text.
  #[default]
  Base,
  /// A detail or an explanation, quieter than what it is about.
  Subdued,
  /// Something that can't be used now.
  Disabled,
}

/// The weight of a piece of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextWeight {
  #[default]
  Regular,
  Medium,
  Semibold,
  Bold,
}

impl TextWeight {
  fn font_weight(self) -> FontWeight {
    match self {
      Self::Regular => FontWeight::NORMAL,
      Self::Medium => FontWeight::MEDIUM,
      Self::Semibold => FontWeight::SEMIBOLD,
      Self::Bold => FontWeight::BOLD,
    }
  }
}

/// The look shared by every text component.
#[derive(Debug, Clone, Copy, Default)]
struct Look {
  size: TextSize,
  weight: TextWeight,
  color: TextColor,
  tone: Option<Tone>,
  mono: bool,
  truncate: bool,
}

impl Look {
  fn apply<E: Styled>(self, element: E, cx: &App) -> E {
    let palette = Theme::palette(cx);
    let color = match (self.tone, self.color) {
      (_, TextColor::Disabled) => palette.text_disabled,
      (Some(tone), _) => palette.tone(tone).text,
      (None, TextColor::Base) => palette.text,
      (None, TextColor::Subdued) => palette.text_secondary,
    };
    let mut element = element
      .text_size(self.size.px())
      .line_height(self.size.line_height())
      .font_weight(self.weight.font_weight())
      .text_color(color);
    if self.mono {
      element = element.font_family(gpui_base::Theme::global(cx).tokens.typography.mono);
    }
    if self.truncate {
      element = element.truncate();
    }
    element
  }
}

/// What names a piece of text in the accessibility tree, which GPUI leaves text out of unless it
/// has an id: where the code makes it and what it says, as GPUI's `text!` does. Equal texts made
/// at one place, as in a loop or a helper, are told apart by [`unique_id`] as they draw.
#[track_caller]
pub(crate) fn call_site_id(content: &SharedString) -> ElementId {
  let location = Location::caller();
  let mut hasher = std::hash::DefaultHasher::new();
  (
    location.file(),
    location.line(),
    location.column(),
    content.as_ref(),
  )
    .hash(&mut hasher);
  ElementId::NamedInteger(CALL_SITE.into(), hasher.finish())
}

const CALL_SITE: &str = "brii-text";

thread_local! {
  /// Per window, how many times each id path was taken during the draw under way.
  static TAKEN: RefCell<HashMap<gpui::WindowId, HashMap<u64, u32>>> = RefCell::default();
}

/// `id`, or, for an id [`call_site_id`] made, `id` with the number of times it was already taken
/// at this place in the tree during this draw. GPUI names an accessibility node by its id path,
/// and drops or, in debug builds, panics on a second node of the same name; numbering repeats in
/// drawing order keeps every copy. The count is cleared once the draw is over, as deferred work
/// runs only after it. An id the app gave is kept as it is: the app made it unique, and a render
/// GPUI throws away, as a list does to measure its items, would otherwise move it along.
pub(crate) fn unique_id(id: ElementId, window: &mut Window, cx: &mut App) -> ElementId {
  if !matches!(&id, ElementId::NamedInteger(name, _) if name == CALL_SITE) {
    return id;
  }
  let path = window.with_global_id(id.clone(), |global_id, _| {
    let mut hasher = std::hash::DefaultHasher::new();
    global_id.hash(&mut hasher);
    hasher.finish()
  });
  let window_id = window.window_handle().window_id();
  let (taken, first_this_draw) = TAKEN.with(|taken| {
    let mut taken = taken.borrow_mut();
    let first = !taken.contains_key(&window_id);
    let count = taken.entry(window_id).or_default().entry(path).or_default();
    let before = *count;
    *count += 1;
    (before, first)
  });
  if first_this_draw {
    cx.defer(move |_| TAKEN.with(|taken| _ = taken.borrow_mut().remove(&window_id)));
  }
  if taken == 0 {
    id
  } else {
    ElementId::NamedChild(std::sync::Arc::new(id), taken.to_string().into())
  }
}

/// Text assistive technology can read, named by an `id` that is the only one in its place, such as
/// a control's own details.
pub(crate) fn readable_once(id: &'static str, content: SharedString) -> gpui::Text {
  gpui::Text::new(id.into(), content)
}

/// A title assistive technology hears as a heading, named by `id`.
pub(crate) fn readable_heading(
  id: impl Into<ElementId>,
  content: SharedString,
) -> impl IntoElement {
  div()
    .id(id)
    .test_support()
    .role(Role::Heading)
    .aria_label(content.clone())
    .child(content)
}

/// Text assistive technology can read, named by `id`.
pub(crate) fn readable(
  id: impl Into<ElementId>,
  content: SharedString,
  window: &mut Window,
  cx: &mut App,
) -> gpui::Text {
  gpui::Text::new(unique_id(id.into(), window, cx), content)
}

/// Builders shared by every text component.
macro_rules! look_builders {
  ($name:ident) => {
    impl $name {
      /// Names the text for assistive technology. Equal texts made at one place are told apart
      /// already; an id of its own keeps a text's name when the ones before it come and go.
      pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
      }

      pub fn size(mut self, size: TextSize) -> Self {
        self.look.size = size;
        self
      }

      pub fn weight(mut self, weight: TextWeight) -> Self {
        self.look.weight = weight;
        self
      }

      pub fn color(mut self, color: TextColor) -> Self {
        self.look.color = color;
        self
      }

      /// Colors the text by what it means, as an error's or a success's.
      pub fn tone(mut self, tone: Tone) -> Self {
        self.look.tone = Some(tone);
        self
      }

      /// Sets the text in the monospaced font, for code, paths and numbers that line up.
      pub fn mono(mut self) -> Self {
        self.look.mono = true;
        self
      }

      /// Keeps the text on one line, cut off with an ellipsis when it doesn't fit.
      pub fn truncate(mut self) -> Self {
        self.look.truncate = true;
        self
      }
    }

    impl Styled for $name {
      fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
      }
    }
  };
}

/// A run of text inside a line, such as a label or a value.
#[derive(IntoElement)]
pub struct Text {
  id: ElementId,
  content: SharedString,
  look: Look,
  style: StyleRefinement,
}

look_builders!(Text);

#[track_caller]
pub fn text(content: impl Into<SharedString>) -> Text {
  let content = content.into();
  Text {
    id: call_site_id(&content),
    content,
    look: Look::default(),
    style: StyleRefinement::default(),
  }
}

impl RenderOnce for Text {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let element = self.look.apply(div(), cx);
    apply_style(element, &self.style).child(readable(self.id, self.content, window, cx))
  }
}

/// A block of prose that wraps across lines.
#[derive(IntoElement)]
pub struct Paragraph {
  id: ElementId,
  content: SharedString,
  look: Look,
  style: StyleRefinement,
}

look_builders!(Paragraph);

#[track_caller]
pub fn paragraph(content: impl Into<SharedString>) -> Paragraph {
  let content = content.into();
  Paragraph {
    id: call_site_id(&content),
    content,
    look: Look::default(),
    style: StyleRefinement::default(),
  }
}

impl RenderOnce for Paragraph {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let element = self.look.apply(div().w_full().whitespace_normal(), cx);
    apply_style(element, &self.style).child(readable(self.id, self.content, window, cx))
  }
}

/// How important a heading is, which sets its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HeadingLevel {
  /// The one title of a window or a screen.
  Title,
  /// The name of a part of a screen.
  #[default]
  Section,
  /// The name of a group inside a section.
  Subsection,
}

impl HeadingLevel {
  fn size(self) -> TextSize {
    match self {
      Self::Title => TextSize::XLarge,
      Self::Section => TextSize::Large,
      Self::Subsection => TextSize::Base,
    }
  }
}

/// The name of a screen or of a part of it. It is announced as a heading to assistive technology.
#[derive(IntoElement)]
pub struct Heading {
  id: ElementId,
  content: SharedString,
  look: Look,
  style: StyleRefinement,
}

look_builders!(Heading);

/// A [`Heading`] at the [`HeadingLevel::Section`] level.
#[track_caller]
pub fn heading(content: impl Into<SharedString>) -> Heading {
  let content = content.into();
  Heading {
    id: call_site_id(&content),
    content,
    look: Look {
      size: HeadingLevel::Section.size(),
      weight: TextWeight::Semibold,
      ..Look::default()
    },
    style: StyleRefinement::default(),
  }
}

impl Heading {
  pub fn level(self, level: HeadingLevel) -> Self {
    self.size(level.size())
  }
}

impl RenderOnce for Heading {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let id = unique_id(self.id, window, cx);
    let element = self.look.apply(div().id(id), cx);
    apply_style(element, &self.style)
      .role(Role::Heading)
      .aria_label(self.content.clone())
      .child(self.content)
  }
}

#[cfg(test)]
mod tests {
  use gpui::{ElementId, Empty, SharedString, TestAppContext};

  use super::{call_site_id, unique_id};

  #[gpui::test]
  fn only_ids_made_from_the_call_site_are_numbered(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| Empty);
    let ids = window
      .update(cx, |_, window, cx| {
        let made = call_site_id(&SharedString::from("Status"));
        let given = ElementId::from("status");
        [
          unique_id(made.clone(), window, cx),
          unique_id(made.clone(), window, cx),
          unique_id(given.clone(), window, cx),
          unique_id(given.clone(), window, cx),
        ]
      })
      .expect("the window is open");

    assert_ne!(
      ids[0], ids[1],
      "a repeated text made at one place gets a number"
    );
    assert_eq!(ids[2], ElementId::from("status"));
    assert_eq!(
      ids[3],
      ElementId::from("status"),
      "an id the app gave is kept"
    );
  }
}
