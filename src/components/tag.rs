//! Tag: a value someone added, such as a filter or a label on an item, that they can take away.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type RemoveHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A label in a rounded box. With [`Tag::on_remove`] it ends in a button that takes it away,
/// which assistive technology hears as "Remove" and the label.
#[derive(IntoElement)]
pub struct Tag {
  id: ElementId,
  label: SharedString,
  disabled: bool,
  on_remove: Option<RemoveHandler>,
}

impl Tag {
  pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
    Self {
      id: id.into(),
      label: label.into(),
      disabled: false,
      on_remove: None,
    }
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  pub fn on_remove(mut self, on_remove: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_remove = Some(Rc::new(on_remove));
    self
  }
}

impl RenderOnce for Tag {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let (ring, hover) = (palette.focus_ring, palette.border_strong);
    let remove_label: SharedString = format!("Remove {}", self.label).into();
    div()
      .id(self.id)
      .flex_none()
      .flex()
      .items_center()
      .gap(Space::Small400.px())
      .h(px(24.0))
      .pl(Space::Small200.px())
      .pr(if self.on_remove.is_some() {
        Space::Small400.px()
      } else {
        Space::Small200.px()
      })
      .rounded(Radius::Base.px())
      .bg(palette.surface_active)
      .text_color(palette.text)
      .text_size(TextSize::Small.px())
      .when(self.disabled, |this| this.opacity(DISABLED_OPACITY))
      .child(readable_once("label", self.label))
      .when_some(self.on_remove, |this, on_remove| {
        this.child(
          gpui_base::Button::new("remove")
            .accessibility_label(remove_label)
            .disabled(self.disabled)
            .on_click(move |_, window, cx| on_remove(window, cx))
            .size(px(16.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(Radius::Small.px())
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
            .child(
              icon(IconName::Close)
                .size(IconSize::XSmall)
                .color(palette.text_secondary),
            ),
        )
      })
  }
}
