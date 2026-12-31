//! Stepper: where the person is in a task of a few steps, such as checking out.

use std::rc::Rc;

use gpui::{
  App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString, Window, div, prelude::*,
  px,
};
use gpui_base::TestSupportExt as _;

use crate::components::focus::focus_ring;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

const MARK: f32 = 24.0;
const LABEL_WIDTH: f32 = 128.0;

/// A step's place against the current one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
  Done,
  Current,
  Ahead,
}

impl Status {
  fn said(self) -> &'static str {
    match self {
      Self::Done => "completed",
      Self::Current => "current",
      Self::Ahead => "not started",
    }
  }
}

/// The steps of a task in a row joined by a line, those done checked and the current one marked:
///
/// ```ignore
/// Stepper::new("checkout")
///   .steps(["Cart", "Shipping", "Payment", "Review"])
///   .current(1)
///   .on_select(|step, window, cx| {})
/// ```
///
/// With [`Stepper::on_select`] a step already done is a button that goes back to it; steps ahead
/// never are. Assistive technology hears a list, each step as in "Shipping, step 2 of 4,
/// current".
#[derive(IntoElement)]
pub struct Stepper {
  id: ElementId,
  label: SharedString,
  steps: Vec<SharedString>,
  current: usize,
  on_select: Option<SelectHandler>,
}

impl Stepper {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      label: SharedString::new_static("Progress"),
      steps: Vec::new(),
      current: 0,
      on_select: None,
    }
  }

  /// What the steps are of, for assistive technology. "Progress" by default.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = label.into();
    self
  }

  pub fn steps(mut self, steps: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
    self.steps = steps.into_iter().map(Into::into).collect();
    self
  }

  /// The index of the step the person is on. Past the last step, every step is done.
  pub fn current(mut self, step: usize) -> Self {
    self.current = step;
    self
  }

  /// Called with the index of a step already done that the person goes back to.
  pub fn on_select(mut self, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
    self.on_select = Some(Rc::new(on_select));
    self
  }
}

impl RenderOnce for Stepper {
  fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let total = self.steps.len();
    let current = self.current;
    let mut row = div()
      .id(self.id)
      .test_support()
      .role(Role::List)
      .aria_label(self.label)
      .flex()
      .items_start()
      .gap(Space::Small400.px());

    for (ix, label) in self.steps.into_iter().enumerate() {
      let status = match ix.cmp(&current) {
        std::cmp::Ordering::Less => Status::Done,
        std::cmp::Ordering::Equal => Status::Current,
        std::cmp::Ordering::Greater => Status::Ahead,
      };
      if ix > 0 {
        row = row.child(
          div()
            .flex_1()
            .min_w(px(8.0))
            // Level with the middle of the marks.
            .mt(Space::Small400.px() + px(MARK / 2.0 - 1.0))
            .h(px(2.0))
            .rounded(Radius::Full.px())
            .bg(if status == Status::Ahead {
              palette.border
            } else {
              palette.brand
            }),
        );
      }

      let mark = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(MARK))
        .rounded(Radius::Full.px())
        .text_size(TextSize::Small.px())
        .font_weight(FontWeight::SEMIBOLD)
        .map(|this| match status {
          Status::Done => this.bg(palette.brand).child(
            icon(IconName::Check)
              .size(IconSize::Small)
              .color(palette.on_brand),
          ),
          Status::Current => this
            .border_2()
            .border_color(palette.brand)
            .text_color(palette.brand)
            .child(SharedString::from((ix + 1).to_string())),
          Status::Ahead => this
            .border_1()
            .border_color(palette.border_strong)
            .text_color(palette.text_secondary)
            .child(SharedString::from((ix + 1).to_string())),
        });
      // The label under the mark wraps when room is short, so a narrow stepper stays readable.
      let face = div()
        .flex()
        .flex_col()
        .min_w_0()
        .items_center()
        .gap(Space::Small400.px())
        .child(mark)
        .child(
          div()
            .font_weight(if status == Status::Current {
              FontWeight::SEMIBOLD
            } else {
              FontWeight::NORMAL
            })
            .text_color(if status == Status::Ahead {
              palette.text_secondary
            } else {
              palette.text
            })
            .max_w(px(LABEL_WIDTH))
            .text_center()
            .text_size(TextSize::Small.px())
            .line_height(TextSize::Small.line_height())
            .child(label.clone()),
        );

      let description =
        SharedString::from(format!("step {} of {total}, {}", ix + 1, status.said()));
      let step = div()
        .id(("step", ix))
        .test_support()
        .role(Role::ListItem)
        .aria_position_in_set(ix + 1)
        .aria_size_of_set(total)
        .flex()
        .min_w_0();
      let step = match self.on_select.clone().filter(|_| status == Status::Done) {
        Some(on_select) => {
          let (ring, hover) = (palette.focus_ring, palette.surface_hover);
          step.child(
            gpui_base::Button::new("go")
              .flex()
              .min_w_0()
              .accessibility_label(label)
              .aria_description(description)
              .on_click(move |_, window, cx| on_select(ix, window, cx))
              .px(Space::Small500.px())
              .py(Space::Small400.px())
              .rounded(Radius::Base.px())
              .cursor_pointer()
              .hover(move |style| style.bg(hover))
              .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
              .child(face),
          )
        }
        None => step
          .aria_label(label)
          .aria_description(description)
          .px(Space::Small500.px())
          .py(Space::Small400.px())
          .child(face),
      };
      row = row.child(step);
    }
    row
  }
}
