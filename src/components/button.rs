//! Button: a label that runs an action when clicked, or on Enter or Space while it has focus.

use gpui::{
  App, BoxShadow, ClickEvent, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, RenderOnce,
  SharedString, Window, div, point, prelude::*, px,
};

use crate::theme::{Palette, Theme};
use crate::tokens::{ControlSize, Tone};

/// The width of the ring around a button the keyboard is on.
const RING_WIDTH: f32 = 2.0;
/// The opacity of a disabled button.
const DISABLED_OPACITY: f32 = 0.5;

/// How much a button stands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
  /// The main action of a screen: one at most.
  Primary,
  /// Any other action.
  #[default]
  Secondary,
  /// A quiet action, with no fill or edge until the pointer is on it.
  Tertiary,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A button with a text label. Focus, the keyboard and what assistive technology hears come from
/// `gpui-base`'s button; brii gives it its look.
#[derive(IntoElement)]
pub struct Button {
  id: ElementId,
  label: SharedString,
  variant: ButtonVariant,
  tone: Tone,
  size: ControlSize,
  disabled: bool,
  full_width: bool,
  accessibility_label: Option<SharedString>,
  focus_handle: Option<FocusHandle>,
  on_click: Option<ClickHandler>,
}

impl Button {
  pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
    Self {
      id: id.into(),
      label: label.into(),
      variant: ButtonVariant::Secondary,
      tone: Tone::Neutral,
      size: ControlSize::Base,
      disabled: false,
      full_width: false,
      accessibility_label: None,
      focus_handle: None,
      on_click: None,
    }
  }

  pub fn variant(mut self, variant: ButtonVariant) -> Self {
    self.variant = variant;
    self
  }

  /// [`Tone::Critical`] for an action that destroys something. Other tones are drawn as neutral.
  pub fn tone(mut self, tone: Tone) -> Self {
    self.tone = tone;
    self
  }

  pub fn size(mut self, size: ControlSize) -> Self {
    self.size = size;
    self
  }

  /// Shows it faded and ignores the pointer and the keyboard.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Makes it as wide as its container.
  pub fn full_width(mut self, full_width: bool) -> Self {
    self.full_width = full_width;
    self
  }

  /// What assistive technology announces in place of the label, when the label alone is unclear.
  pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
    self.accessibility_label = Some(label.into());
    self
  }

  /// Uses a focus handle the caller owns, to move focus to the button from code.
  pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
    self.focus_handle = Some(focus_handle.clone());
    self
  }

  pub fn on_click(
    mut self,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_click = Some(Box::new(on_click));
    self
  }
}

/// A button's colors at rest, under the pointer and pressed.
struct Look {
  background: Hsla,
  hover: Hsla,
  pressed: Hsla,
  border: Option<Hsla>,
  text: Hsla,
}

fn look(variant: ButtonVariant, tone: Tone, palette: &Palette) -> Look {
  let critical = tone == Tone::Critical;
  match variant {
    ButtonVariant::Primary => {
      let fill = if critical {
        palette.critical.fill
      } else {
        palette.brand
      };
      Look {
        background: fill,
        hover: fill.blend(gpui::white().opacity(0.12)),
        pressed: fill.blend(gpui::black().opacity(0.12)),
        border: None,
        text: if critical {
          palette.critical.on_fill
        } else {
          palette.on_brand
        },
      }
    }
    ButtonVariant::Secondary => Look {
      background: palette.surface,
      hover: palette.surface_hover,
      pressed: palette.surface_active,
      border: Some(palette.border_strong),
      text: if critical {
        palette.critical.text
      } else {
        palette.text
      },
    },
    ButtonVariant::Tertiary => Look {
      background: gpui::transparent_black(),
      hover: palette.surface_hover,
      pressed: palette.surface_active,
      border: None,
      text: if critical {
        palette.critical.text
      } else {
        palette.text
      },
    },
  }
}

/// The ring around a button the keyboard is on: a shadow, so showing it moves nothing.
fn focus_ring(color: Hsla) -> BoxShadow {
  BoxShadow {
    color,
    offset: point(px(0.0), px(0.0)),
    blur_radius: px(0.0),
    spread_radius: px(RING_WIDTH),
    inset: false,
  }
}

impl RenderOnce for Button {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = Theme::palette(cx);
    let look = look(self.variant, self.tone, palette);
    let ring = palette.focus_ring;
    let radius = self.size.radius().px();
    let (hover, pressed) = (look.hover, look.pressed);

    gpui_base::Button::new(self.id)
      .h(self.size.height())
      .px(self.size.padding_x())
      .rounded(radius)
      .bg(look.background)
      .text_color(look.text)
      .text_size(self.size.text().px())
      .font_weight(FontWeight::MEDIUM)
      .when_some(look.border, |this, color| {
        this.border_1().border_color(color)
      })
      .when(self.full_width, |this| this.w_full())
      .hover(move |style| style.bg(hover))
      .active(move |style| style.bg(pressed))
      .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
      .disabled(self.disabled)
      .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY)))
      .when_some(self.accessibility_label, |this, label| {
        this.accessibility_label(label)
      })
      .when_some(self.focus_handle, |this, handle| this.track_focus(&handle))
      .when_some(self.on_click, |this, on_click| this.on_click(on_click))
      .child(div().child(self.label))
  }
}
