//! The active theme: the palette every component draws with, installed once with [`init`].

use gpui::{App, Global, Hsla, rgba};

use crate::tokens::Tone;

/// Whether a theme is meant for a light or a dark system appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Appearance {
  Light,
  Dark,
}

/// The four colors of a [`Tone`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToneColors {
  /// Text and icons in the tone, over an ordinary surface.
  pub text: Hsla,
  /// A soft wash behind something in the tone, such as a banner or a badge.
  pub surface: Hsla,
  /// A solid fill in the tone, such as a primary button's or a strong badge's.
  pub fill: Hsla,
  /// Text and icons over [`ToneColors::fill`].
  pub on_fill: Hsla,
}

/// Every color role. Components take their colors from here and never from a literal, so a theme
/// changes all of them at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
  /// The window behind everything.
  pub background: Hsla,
  /// Cards, menus and other panels over the background.
  pub surface: Hsla,
  /// A surface, a row or a quiet button under the pointer.
  pub surface_hover: Hsla,
  /// A surface being pressed, or the one that is selected.
  pub surface_active: Hsla,
  /// A surface set back from the rest, such as a code block or a well.
  pub surface_sunken: Hsla,
  /// The inside of a field.
  pub surface_input: Hsla,
  /// The edge of a card, and a divider.
  pub border: Hsla,
  /// The edge of a field or of a secondary button.
  pub border_strong: Hsla,
  /// The ring around whatever has the keyboard.
  pub focus_ring: Hsla,
  /// Text and icons.
  pub text: Hsla,
  /// Text that explains or adds detail, quieter than what it is about.
  pub text_secondary: Hsla,
  /// Text of something that can't be used now.
  pub text_disabled: Hsla,
  /// A link.
  pub text_link: Hsla,
  /// The wash behind selected text.
  pub selection: Hsla,
  /// The fill of the one main action of a screen.
  pub brand: Hsla,
  /// Text and icons over [`Palette::brand`].
  pub on_brand: Hsla,
  pub info: ToneColors,
  pub success: ToneColors,
  pub caution: ToneColors,
  pub warning: ToneColors,
  pub critical: ToneColors,
}

impl Palette {
  /// The colors of `tone`. A neutral tone is built from the surfaces.
  pub fn tone(&self, tone: Tone) -> ToneColors {
    match tone {
      Tone::Neutral => ToneColors {
        text: self.text_secondary,
        surface: self.surface_active,
        fill: self.text,
        on_fill: self.background,
      },
      Tone::Info => self.info,
      Tone::Success => self.success,
      Tone::Caution => self.caution,
      Tone::Warning => self.warning,
      Tone::Critical => self.critical,
    }
  }
}

/// A theme: an appearance and its palette.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
  pub appearance: Appearance,
  pub palette: Palette,
}

impl Global for Theme {}

impl Theme {
  /// The installed theme. Falls back to [`Theme::light`] before [`init`] has run.
  pub fn of(cx: &App) -> &Self {
    cx.try_global::<Self>().unwrap_or(&*LIGHT)
  }

  /// The installed palette.
  pub fn palette(cx: &App) -> &Palette {
    &Self::of(cx).palette
  }

  /// The theme for `appearance`.
  pub fn for_appearance(appearance: Appearance) -> Self {
    match appearance {
      Appearance::Light => Self::light(),
      Appearance::Dark => Self::dark(),
    }
  }

  pub fn light() -> Self {
    *LIGHT
  }

  pub fn dark() -> Self {
    *DARK
  }
}

/// Sets brii up and makes `theme` the one every component draws with. Call it once, before the
/// first window opens: it also sets up `gpui-base`, whose controls bind their keys then, and the
/// layer [`crate::toast`] shows on. Switch themes later with [`set_theme`].
pub fn init(theme: Theme, cx: &mut App) {
  if !cx.has_global::<BaseReady>() {
    gpui_base::init(cx);
    cx.bind_keys([gpui::KeyBinding::new(
      "enter",
      gpui::NoAction,
      Some(crate::components::focus::PICKER_PANEL),
    )]);
    gpui_base::Root::register_plugin(cx, crate::components::toast::Toasts::new);
    cx.set_global(BaseReady);
  }
  set_theme(theme, cx);
}

/// Marks that `gpui-base` was set up, apart from the theme: [`set_theme`] may run first.
struct BaseReady;

impl Global for BaseReady {}

/// Makes `theme` the one every component draws with, and hands its colors to `gpui-base`'s
/// controls. Open windows redraw with it.
pub fn set_theme(theme: Theme, cx: &mut App) {
  let palette = theme.palette;
  let base = gpui_base::Theme::global_mut(cx);
  base.appearance = match theme.appearance {
    Appearance::Light => gpui_base::ThemeAppearance::Light,
    Appearance::Dark => gpui_base::ThemeAppearance::Dark,
  };
  let colors = &mut base.tokens.colors;
  colors.background = palette.background;
  colors.foreground = palette.text;
  colors.surface = palette.surface;
  colors.surface_foreground = palette.text;
  colors.primary = palette.brand;
  colors.primary_foreground = palette.on_brand;
  colors.secondary = palette.surface_active;
  colors.secondary_foreground = palette.text;
  colors.muted = palette.surface_sunken;
  colors.muted_foreground = palette.text_secondary;
  colors.accent = palette.surface_hover;
  colors.accent_foreground = palette.text;
  colors.destructive = palette.critical.fill;
  colors.destructive_foreground = palette.critical.on_fill;
  colors.border = palette.border;
  colors.input = palette.border_strong;
  colors.ring = palette.focus_ring;
  colors.selection = palette.selection;
  cx.set_global(theme);
  cx.refresh_windows();
}

fn hex(value: u32) -> Hsla {
  Hsla::from(rgba(value))
}

const fn tone(text: u32, surface: u32, fill: u32, on_fill: u32) -> [u32; 4] {
  [text, surface, fill, on_fill]
}

fn tone_colors([text, surface, fill, on_fill]: [u32; 4]) -> ToneColors {
  ToneColors {
    text: hex(text),
    surface: hex(surface),
    fill: hex(fill),
    on_fill: hex(on_fill),
  }
}

/// A theme's colors as `0xRRGGBBAA`, so the built-in themes can be constants.
struct Swatches {
  background: u32,
  surface: u32,
  surface_hover: u32,
  surface_active: u32,
  surface_sunken: u32,
  surface_input: u32,
  border: u32,
  border_strong: u32,
  focus_ring: u32,
  text: u32,
  text_secondary: u32,
  text_disabled: u32,
  text_link: u32,
  selection: u32,
  brand: u32,
  on_brand: u32,
  info: [u32; 4],
  success: [u32; 4],
  caution: [u32; 4],
  warning: [u32; 4],
  critical: [u32; 4],
}

impl Swatches {
  fn palette(&self) -> Palette {
    Palette {
      background: hex(self.background),
      surface: hex(self.surface),
      surface_hover: hex(self.surface_hover),
      surface_active: hex(self.surface_active),
      surface_sunken: hex(self.surface_sunken),
      surface_input: hex(self.surface_input),
      border: hex(self.border),
      border_strong: hex(self.border_strong),
      focus_ring: hex(self.focus_ring),
      text: hex(self.text),
      text_secondary: hex(self.text_secondary),
      text_disabled: hex(self.text_disabled),
      text_link: hex(self.text_link),
      selection: hex(self.selection),
      brand: hex(self.brand),
      on_brand: hex(self.on_brand),
      info: tone_colors(self.info),
      success: tone_colors(self.success),
      caution: tone_colors(self.caution),
      warning: tone_colors(self.warning),
      critical: tone_colors(self.critical),
    }
  }
}

// brii's own palette: cool neutrals with a faint violet cast, and an indigo-violet brand.

const LIGHT_SWATCHES: Swatches = Swatches {
  background: 0xf6f6f9ff,
  surface: 0xffffffff,
  surface_hover: 0xf0f0f5ff,
  surface_active: 0xe8e8efff,
  surface_sunken: 0xeeeef3ff,
  surface_input: 0xffffffff,
  border: 0xe3e3eaff,
  border_strong: 0xcfcfdaff,
  focus_ring: 0x5b4ce0ff,
  text: 0x1b1a24ff,
  text_secondary: 0x626175ff,
  text_disabled: 0xa5a4b5ff,
  text_link: 0x4a3bcfff,
  selection: 0xd9d4ffff,
  brand: 0x5b4ce0ff,
  on_brand: 0xffffffff,
  info: tone(0x1f5aa8ff, 0xe2edfbff, 0x2b6fd1ff, 0xffffffff),
  success: tone(0x136c4aff, 0xddf3e8ff, 0x1d8a5fff, 0xffffffff),
  caution: tone(0x7a5a00ff, 0xfbf1ccff, 0xe8b923ff, 0x1b1a24ff),
  warning: tone(0xa14a0bff, 0xfde6d3ff, 0xd9661bff, 0xffffffff),
  critical: tone(0xb4232fff, 0xfbe1e3ff, 0xcf3341ff, 0xffffffff),
};

const DARK_SWATCHES: Swatches = Swatches {
  background: 0x121118ff,
  surface: 0x1a1922ff,
  surface_hover: 0x24232eff,
  surface_active: 0x2c2b37ff,
  surface_sunken: 0x0d0c12ff,
  surface_input: 0x16151dff,
  border: 0x2a2935ff,
  border_strong: 0x3a3946ff,
  focus_ring: 0x8f84ffff,
  text: 0xededf3ff,
  text_secondary: 0xa09fb2ff,
  text_disabled: 0x5f5e6eff,
  text_link: 0xa49bffff,
  selection: 0x3b3280ff,
  brand: 0x6b5cf0ff,
  on_brand: 0xffffffff,
  info: tone(0x7fb2ffff, 0x7fb2ff24, 0x2b6fd1ff, 0xffffffff),
  success: tone(0x5fd3a0ff, 0x5fd3a024, 0x1d8a5fff, 0xffffffff),
  caution: tone(0xf2cf5bff, 0xf2cf5b24, 0xe8b923ff, 0x1b1a24ff),
  warning: tone(0xffa066ff, 0xffa06624, 0xd9661bff, 0xffffffff),
  critical: tone(0xff7a85ff, 0xff7a8524, 0xcf3341ff, 0xffffffff),
};

static LIGHT: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| Theme {
  appearance: Appearance::Light,
  palette: LIGHT_SWATCHES.palette(),
});

static DARK: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| Theme {
  appearance: Appearance::Dark,
  palette: DARK_SWATCHES.palette(),
});
