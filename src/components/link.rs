//! Link: text that takes the person somewhere, in the app or in the browser.

use std::rc::Rc;

use gpui::{
  App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};
use gpui_base::TestSupportExt as _;

use crate::components::focus::{DISABLED_OPACITY, RING_WIDTH};
use crate::theme::Theme;
use crate::tokens::{Radius, TextSize, Tone};

/// The room between a link's text and its focus ring.
const RING_GAP: f32 = 2.0;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A link. With an [`Link::href`] it opens that URL in the browser; with [`Link::on_click`] it
/// runs the action instead, for a link to another screen of the app.
#[derive(IntoElement)]
pub struct Link {
  id: ElementId,
  label: SharedString,
  href: Option<SharedString>,
  tone: Option<Tone>,
  size: TextSize,
  disabled: bool,
  on_click: Option<ClickHandler>,
}

impl Link {
  pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
    Self {
      id: id.into(),
      label: label.into(),
      href: None,
      tone: None,
      size: TextSize::Base,
      disabled: false,
      on_click: None,
    }
  }

  /// The URL the link opens in the browser.
  pub fn href(mut self, href: impl Into<SharedString>) -> Self {
    self.href = Some(href.into());
    self
  }

  /// Colors the link by what it means, as [`Tone::Critical`] for one that removes something.
  pub fn tone(mut self, tone: Tone) -> Self {
    self.tone = Some(tone);
    self
  }

  /// Matches the link to the text around it.
  pub fn size(mut self, size: TextSize) -> Self {
    self.size = size;
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  pub fn on_click(
    mut self,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_click = Some(Rc::new(on_click));
    self
  }
}

impl RenderOnce for Link {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let color = match self.tone {
      Some(tone) => palette.tone(tone).text,
      None => palette.text_link,
    };
    let id = self.id.clone();
    // Observed by id, as gpui-base's own buttons are, so UI tests can find it.
    div().id(id).test_support().child(
      gpui_base::Link::new(self.id)
        .accessibility_label(self.label.clone())
        .disabled(self.disabled)
        .when_some(self.href, |this, href| this.href(href))
        .map(|this| match self.on_click {
          Some(on_click) => this.on_activate(move |event, window, cx| on_click(event, window, cx)),
          None => this.open_with(|href, _, _, cx| cx.open_url(href)),
        })
        .text_size(self.size.px())
        .line_height(self.size.line_height())
        .text_color(color)
        .rounded(Radius::Small.px())
        .cursor_pointer()
        .hover(|style| style.underline())
        // A border, not the shadow other controls use: GPUI fills a shadow in under the element,
        // and a link has no background to cover it. The margin keeps the text where it was.
        .p(px(RING_GAP))
        .border(px(RING_WIDTH))
        .border_color(gpui::transparent_black())
        .m(px(-RING_WIDTH - RING_GAP))
        .focus_visible(move |style| style.border_color(palette.focus_ring))
        .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY).cursor_default()))
        .child(div().child(self.label)),
    )
  }
}
