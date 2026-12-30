//! Text, Paragraph and Heading: every piece of text outside a control uses one of them.

use gpui::{
  App, FontWeight, IntoElement, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window,
  div, prelude::*,
};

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

/// Builders shared by every text component.
macro_rules! look_builders {
  ($name:ident) => {
    impl $name {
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
  content: SharedString,
  look: Look,
  style: StyleRefinement,
}

look_builders!(Text);

pub fn text(content: impl Into<SharedString>) -> Text {
  Text {
    content: content.into(),
    look: Look::default(),
    style: StyleRefinement::default(),
  }
}

impl RenderOnce for Text {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let element = self.look.apply(div(), cx);
    apply_style(element, &self.style).child(self.content)
  }
}

/// A block of prose that wraps across lines.
#[derive(IntoElement)]
pub struct Paragraph {
  content: SharedString,
  look: Look,
  style: StyleRefinement,
}

look_builders!(Paragraph);

pub fn paragraph(content: impl Into<SharedString>) -> Paragraph {
  Paragraph {
    content: content.into(),
    look: Look::default(),
    style: StyleRefinement::default(),
  }
}

impl RenderOnce for Paragraph {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let element = self.look.apply(div().w_full().whitespace_normal(), cx);
    apply_style(element, &self.style).child(self.content)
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
  content: SharedString,
  look: Look,
  style: StyleRefinement,
}

look_builders!(Heading);

/// A [`Heading`] at the [`HeadingLevel::Section`] level.
pub fn heading(content: impl Into<SharedString>) -> Heading {
  Heading {
    content: content.into(),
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
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Accessibility roles need a stateful element; the text names it, as headings rarely repeat
    // inside one parent.
    let element = self.look.apply(div().id(self.content.clone()), cx);
    apply_style(element, &self.style)
      .role(Role::Heading)
      .aria_label(self.content.clone())
      .child(self.content)
  }
}
