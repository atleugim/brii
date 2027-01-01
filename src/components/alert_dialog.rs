//! AlertDialog: asks the person to confirm a change that matters before it happens.

use std::rc::Rc;

use gpui::{
  App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};
use gpui_base::DialogPopup;

use crate::components::button::{Button, ButtonVariant};
use crate::components::focus::hold_focus;
use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize, Tone};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

const WIDTH: f32 = 420.0;

/// A question over the whole window with two answers: go ahead, or cancel. Unlike a
/// [`Modal`](super::Modal), a press on the backdrop does not close it; the person has to answer.
/// The app owns whether it is open and stops showing it from either answer:
///
/// ```ignore
/// AlertDialog::new("delete")
///   .open(self.deleting)
///   .title("Delete 3 products?")
///   .description("This can't be undone.")
///   .confirm("Delete", |window, cx| {})
///   .on_cancel(|window, cx| {})
/// ```
///
/// Escape and Cancel call [`AlertDialog::on_cancel`]. Tab stays inside and reaches Cancel first,
/// and Enter does nothing until a button has focus, so a stray key never confirms. Assistive
/// technology hears an alert dialog named by the title and described by the description.
#[derive(IntoElement)]
pub struct AlertDialog {
  id: ElementId,
  open: bool,
  title: SharedString,
  description: Option<SharedString>,
  confirm: Option<(SharedString, Handler)>,
  cancel_label: SharedString,
  on_cancel: Option<Handler>,
  tone: Tone,
}

impl AlertDialog {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      open: false,
      title: SharedString::default(),
      description: None,
      confirm: None,
      cancel_label: SharedString::new_static("Cancel"),
      on_cancel: None,
      tone: Tone::Critical,
    }
  }

  pub fn open(mut self, open: bool) -> Self {
    self.open = open;
    self
  }

  /// The question, at the top. Assistive technology names the dialog by it.
  pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    self.title = title.into();
    self
  }

  /// What going ahead does, under the question.
  pub fn description(mut self, description: impl Into<SharedString>) -> Self {
    self.description = Some(description.into());
    self
  }

  /// The button that goes ahead, as in "Delete", and what it does.
  pub fn confirm(
    mut self,
    label: impl Into<SharedString>,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
  ) -> Self {
    self.confirm = Some((label.into(), Rc::new(on_confirm)));
    self
  }

  /// The tone of the confirm button: critical by default, for a change that destroys something.
  pub fn tone(mut self, tone: Tone) -> Self {
    self.tone = tone;
    self
  }

  /// The label of the button that backs out. "Cancel" by default.
  pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
    self.cancel_label = label.into();
    self
  }

  /// Called when the person backs out, with Cancel or Escape.
  pub fn on_cancel(mut self, on_cancel: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_cancel = Some(Rc::new(on_cancel));
    self
  }
}

impl RenderOnce for AlertDialog {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let focus = hold_focus((self.id.clone(), "alert").into(), self.open, window, cx);

    let cancel = Button::new("cancel", self.cancel_label)
      .when_some(self.on_cancel.clone(), |this, on_cancel| {
        this.on_click(move |_, window, cx| on_cancel(window, cx))
      });
    let confirm = self.confirm.map(|(label, on_confirm)| {
      Button::new("confirm", label)
        .variant(ButtonVariant::Primary)
        .tone(self.tone)
        .on_click(move |_, window, cx| on_confirm(window, cx))
    });

    let popup = DialogPopup::new()
      .w(px(WIDTH))
      .max_w_full()
      .flex()
      .flex_col()
      .gap(Space::Base.px())
      .p(Space::Large200.px())
      .rounded(Radius::XLarge.px())
      .border_1()
      .border_color(palette.border)
      .bg(palette.surface)
      .shadow(vec![gpui::BoxShadow {
        color: gpui::black().opacity(0.24),
        offset: gpui::point(px(0.0), px(12.0)),
        blur_radius: px(32.0),
        spread_radius: px(-8.0),
        inset: false,
      }])
      .text_color(palette.text)
      .child(
        div()
          .text_size(TextSize::Large.px())
          .line_height(TextSize::Large.line_height())
          .font_weight(FontWeight::SEMIBOLD)
          .child(readable_once("title", self.title.clone())),
      )
      .when_some(self.description.clone(), |this, description| {
        this.child(
          div()
            .text_size(TextSize::Base.px())
            .line_height(TextSize::Base.line_height())
            .text_color(palette.text_secondary)
            .child(readable_once("description", description)),
        )
      })
      .child(
        div()
          .mt(Space::Small200.px())
          .flex()
          .justify_end()
          .gap(Space::Small200.px())
          .child(cancel)
          .children(confirm),
      );

    let on_cancel = self.on_cancel;
    gpui_base::AlertDialog::new(cx)
      .focus_handle(focus)
      .open(self.open)
      .accessibility_label(self.title)
      .when_some(self.description, |this, description| {
        this.accessibility_description(description)
      })
      .on_open_change(move |open, _, window, cx| {
        if !open && let Some(on_cancel) = &on_cancel {
          on_cancel(window, cx);
        }
      })
      // Enter answers only through the focused button, never the dialog itself.
      .on_ok(|_, _, _| false)
      .backdrop(div().absolute().inset_0().bg(gpui::black().opacity(0.45)))
      .popup(popup)
  }
}
