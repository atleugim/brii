//! Banner: a message about the state of a screen or of a task, which stays until it is dealt with.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString, Window, div,
  prelude::*, px,
};

use gpui_base::TestSupportExt as _;

use crate::components::focus::focus_ring;
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize, Tone};

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A message in a tinted panel, colored by its [`Tone`] with an icon to match. Its children say
/// more under the title, and can hold the actions. A [`Tone::Critical`] banner is announced to
/// assistive technology at once; the others when it gets to them.
///
/// ```ignore
/// Banner::new("sync").tone(Tone::Warning).title("Sync paused")
///   .child(paragraph("Reconnect to resume."))
///   .on_dismiss(|_, _| {})
/// ```
#[derive(IntoElement)]
pub struct Banner {
  id: ElementId,
  tone: Tone,
  title: Option<SharedString>,
  on_dismiss: Option<DismissHandler>,
  children: Vec<AnyElement>,
}

impl Banner {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      tone: Tone::Info,
      title: None,
      on_dismiss: None,
      children: Vec::new(),
    }
  }

  pub fn tone(mut self, tone: Tone) -> Self {
    self.tone = tone;
    self
  }

  pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    self.title = Some(title.into());
    self
  }

  /// Shows a close button that calls `on_dismiss`; the app then stops drawing the banner.
  pub fn on_dismiss(mut self, on_dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_dismiss = Some(Rc::new(on_dismiss));
    self
  }
}

impl gpui::ParentElement for Banner {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.children.extend(elements);
  }
}

impl RenderOnce for Banner {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let colors = palette.tone(self.tone);
    let mark = match self.tone {
      Tone::Success => IconName::CircleCheck,
      Tone::Caution | Tone::Warning => IconName::TriangleAlert,
      Tone::Critical => IconName::CircleAlert,
      Tone::Neutral | Tone::Info => IconName::Info,
    };
    let role = if self.tone == Tone::Critical {
      Role::Alert
    } else {
      Role::Status
    };
    let ring = palette.focus_ring;
    let hover = palette.surface_hover;

    div()
      .id(self.id)
      // Observed by id, as gpui-base's own controls are, so UI tests can find it.
      .test_support()
      .role(role)
      .when_some(self.title.clone(), |this, title| this.aria_label(title))
      .flex()
      .items_start()
      .gap(Space::Small200.px())
      .p(Space::Base.px())
      .rounded(Radius::XLarge.px())
      .border_1()
      .border_color(colors.text.opacity(0.25))
      .bg(colors.surface)
      .text_size(TextSize::Base.px())
      .line_height(TextSize::Base.line_height())
      .text_color(palette.text)
      .child(
        div()
          .flex_none()
          .h(TextSize::Base.line_height())
          .flex()
          .items_center()
          .child(icon(mark).size(IconSize::Base).color(colors.text)),
      )
      .child(
        div()
          .flex_1()
          .min_w_0()
          .flex()
          .flex_col()
          .gap(Space::Small400.px())
          .when_some(self.title, |this, title| {
            this.child(
              div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(readable_once("title", title)),
            )
          })
          .children(self.children),
      )
      .when_some(self.on_dismiss, |this, on_dismiss| {
        this.child(
          gpui_base::Button::new("dismiss")
            .accessibility_label("Dismiss")
            .on_click(move |_, window, cx| on_dismiss(window, cx))
            .flex_none()
            .size(px(20.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(Radius::Base.px())
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
            .child(
              icon(IconName::Close)
                .size(IconSize::Small)
                .color(palette.text_secondary),
            ),
        )
      })
  }
}
