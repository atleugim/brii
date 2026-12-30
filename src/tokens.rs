//! The scales every component measures with: space, corner radii, text sizes, and the tones that
//! say what something means.

use gpui::{Pixels, px};

/// The spacing scale, for gaps and padding. `Base` is the default step; each `Small` step is a
/// little tighter and each `Large` one a little looser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Space {
  #[default]
  None,
  Small500,
  Small400,
  Small300,
  Small200,
  Small100,
  Base,
  Large100,
  Large200,
  Large300,
  Large400,
  Large500,
}

impl Space {
  /// The usual tight step.
  pub const SMALL: Self = Self::Small100;
  /// The usual loose step.
  pub const LARGE: Self = Self::Large100;

  pub fn px(self) -> Pixels {
    px(match self {
      Self::None => 0.0,
      Self::Small500 => 2.0,
      Self::Small400 => 4.0,
      Self::Small300 => 6.0,
      Self::Small200 => 8.0,
      Self::Small100 => 10.0,
      Self::Base => 12.0,
      Self::Large100 => 16.0,
      Self::Large200 => 20.0,
      Self::Large300 => 24.0,
      Self::Large400 => 32.0,
      Self::Large500 => 40.0,
    })
  }
}

/// Corner radii.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Radius {
  #[default]
  None,
  /// Keys, badges and small marks.
  Small,
  /// Small controls and the items of a menu.
  Base,
  /// Controls, fields, cards and menus.
  Large,
  /// Panels that float on their own, such as notices and dialogs.
  XLarge,
  /// A pill or a circle.
  Full,
}

impl Radius {
  pub fn px(self) -> Pixels {
    px(match self {
      Self::None => 0.0,
      Self::Small => 4.0,
      Self::Base => 6.0,
      Self::Large => 10.0,
      Self::XLarge => 14.0,
      Self::Full => 9999.0,
    })
  }
}

/// Text sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextSize {
  /// Badges, keys and small details.
  XSmall,
  /// Rows, labels over lists, and notes.
  Small,
  /// Controls, menus and paragraphs.
  #[default]
  Base,
  /// The name of a part of a screen.
  Large,
  /// The title of a screen.
  XLarge,
  /// A title that stands alone, such as an empty state's.
  XXLarge,
}

impl TextSize {
  pub fn px(self) -> Pixels {
    px(match self {
      Self::XSmall => 11.0,
      Self::Small => 12.0,
      Self::Base => 13.0,
      Self::Large => 15.0,
      Self::XLarge => 18.0,
      Self::XXLarge => 22.0,
    })
  }

  /// The line height that reads well at this size.
  pub fn line_height(self) -> Pixels {
    px(match self {
      Self::XSmall => 14.0,
      Self::Small => 16.0,
      Self::Base => 18.0,
      Self::Large => 20.0,
      Self::XLarge => 24.0,
      Self::XXLarge => 28.0,
    })
  }
}

/// What something means, which decides its color: a badge, a banner, a button that deletes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tone {
  /// No particular meaning.
  #[default]
  Neutral,
  /// Something worth knowing.
  Info,
  /// Something that went well or is done.
  Success,
  /// Something to keep an eye on, not yet a problem.
  Caution,
  /// Something that needs attention soon.
  Warning,
  /// An error, or an action that destroys something.
  Critical,
}

/// The two heights a control comes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ControlSize {
  /// Inside a row, a header or a bar.
  Small,
  /// Everywhere else.
  #[default]
  Base,
}

impl ControlSize {
  pub fn height(self) -> Pixels {
    px(match self {
      Self::Small => 28.0,
      Self::Base => 32.0,
    })
  }

  pub fn padding_x(self) -> Pixels {
    match self {
      Self::Small => Space::Small200.px(),
      Self::Base => Space::Base.px(),
    }
  }

  pub fn radius(self) -> Radius {
    match self {
      Self::Small => Radius::Base,
      Self::Base => Radius::Large,
    }
  }

  pub fn text(self) -> TextSize {
    match self {
      Self::Small => TextSize::XSmall,
      Self::Base => TextSize::Base,
    }
  }
}
