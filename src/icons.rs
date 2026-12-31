//! The icons brii's components draw, from Lucide (ISC, see `assets/icons/LICENSE`). They are
//! bundled in the binary, so drawing one never touches the disk.
//!
//! GPUI loads an SVG through the app's asset source. Give the app [`Assets`], or call [`load`]
//! from the app's own source:
//!
//! ```ignore
//! gpui_platform::application().with_assets(brii::Assets).run(|cx| { /* ... */ });
//! ```

use std::borrow::Cow;

use gpui::{
  App, AssetSource, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Window, prelude::*, px,
  svg,
};

use crate::theme::Theme;

macro_rules! icons {
  ($($variant:ident => $name:literal),+ $(,)?) => {
    /// An icon brii bundles.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum IconName {
      $($variant),+
    }

    impl IconName {
      /// The path the icon is served at.
      pub fn path(self) -> &'static str {
        match self {
          $(Self::$variant => concat!("brii/icons/", $name, ".svg")),+
        }
      }
    }

    /// The SVG served at `path`, if it is one of brii's.
    pub fn load(path: &str) -> Option<&'static [u8]> {
      match path {
        $(concat!("brii/icons/", $name, ".svg") => {
          Some(include_bytes!(concat!("../assets/icons/", $name, ".svg")))
        })+
        _ => None,
      }
    }
  };
}

icons! {
  Check => "check",
  Minus => "minus",
  Plus => "plus",
  ChevronDown => "chevron-down",
  ChevronUp => "chevron-up",
  ChevronLeft => "chevron-left",
  ChevronRight => "chevron-right",
  Close => "x",
  Search => "search",
  Eye => "eye",
  EyeOff => "eye-off",
  Ellipsis => "ellipsis",
  Info => "info",
  CircleAlert => "circle-alert",
  TriangleAlert => "triangle-alert",
  CircleCheck => "circle-check",
  ExternalLink => "external-link",
  Loader => "loader-circle",
  Image => "image",
  ArrowLeft => "arrow-left",
  Inbox => "inbox",
  Calendar => "calendar",
  Upload => "upload",
  Play => "play",
}

/// An asset source that serves brii's icons and nothing else.
pub struct Assets;

impl AssetSource for Assets {
  fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
    Ok(load(path).map(Cow::Borrowed))
  }

  fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
    Ok(Vec::new())
  }
}

/// How big an icon is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconSize {
  /// Inside a checkbox or a small control.
  XSmall,
  /// Beside small text.
  Small,
  /// Beside ordinary text and in controls.
  #[default]
  Base,
  /// On its own, as in an empty state.
  Large,
}

impl IconSize {
  pub fn px(self) -> Pixels {
    px(match self {
      Self::XSmall => 12.0,
      Self::Small => 14.0,
      Self::Base => 16.0,
      Self::Large => 20.0,
    })
  }
}

/// One of brii's icons. It takes the text color unless given one.
#[derive(IntoElement)]
pub struct Icon {
  name: IconName,
  size: IconSize,
  color: Option<Hsla>,
}

pub fn icon(name: IconName) -> Icon {
  Icon {
    name,
    size: IconSize::Base,
    color: None,
  }
}

impl Icon {
  pub fn size(mut self, size: IconSize) -> Self {
    self.size = size;
    self
  }

  pub fn color(mut self, color: Hsla) -> Self {
    self.color = Some(color);
    self
  }
}

impl RenderOnce for Icon {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let color = self.color.unwrap_or(Theme::palette(cx).text);
    svg()
      .flex_none()
      .path(self.name.path())
      .size(self.size.px())
      .text_color(color)
  }
}
