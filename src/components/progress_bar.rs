//! ProgressBar: how far along a task is.

use std::time::Duration;

use gpui::{
  Animation, AnimationExt as _, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div,
  prelude::*, px, relative,
};

use crate::theme::Theme;
use crate::tokens::{Radius, Tone};

/// How thick a [`ProgressBar`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressSize {
  Small,
  #[default]
  Base,
}

/// A bar that fills as a task goes on, from 0 to 100. Without a known amount, it is
/// [`ProgressBar::indeterminate`]: a band moves along it, or, with reduced motion, it holds still.
#[derive(IntoElement)]
pub struct ProgressBar {
  id: ElementId,
  progress: f32,
  indeterminate: bool,
  tone: Tone,
  size: ProgressSize,
  label: Option<SharedString>,
}

impl ProgressBar {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      progress: 0.0,
      indeterminate: false,
      tone: Tone::Neutral,
      size: ProgressSize::Base,
      label: None,
    }
  }

  /// How much is done, from 0 to 100.
  pub fn progress(mut self, progress: f32) -> Self {
    self.progress = progress;
    self
  }

  pub fn indeterminate(mut self, indeterminate: bool) -> Self {
    self.indeterminate = indeterminate;
    self
  }

  /// [`Tone::Neutral`] fills it with the brand color; another tone, as [`Tone::Critical`] for a
  /// task that failed, with that tone's.
  pub fn tone(mut self, tone: Tone) -> Self {
    self.tone = tone;
    self
  }

  pub fn size(mut self, size: ProgressSize) -> Self {
    self.size = size;
    self
  }

  /// What assistive technology calls the task, such as "Uploading photos".
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }
}

impl RenderOnce for ProgressBar {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = Theme::palette(cx);
    let fill = match self.tone {
      Tone::Neutral => palette.brand,
      tone => palette.tone(tone).fill,
    };
    let height = match self.size {
      ProgressSize::Small => 4.0,
      ProgressSize::Base => 8.0,
    };
    let still = cx.reduce_motion();
    let bar = div()
      .absolute()
      .top_0()
      .h_full()
      .rounded(Radius::Full.px())
      .bg(fill);
    let indicator = if !self.indeterminate {
      bar
        .left_0()
        .w(relative(fraction(self.progress)))
        .into_any_element()
    } else if still {
      bar.left_0().w_full().opacity(0.4).into_any_element()
    } else {
      bar
        .w(relative(0.3))
        .with_animation(
          (self.id.clone(), "band"),
          Animation::new(Duration::from_millis(1400)).repeat(),
          |bar, delta| bar.left(relative(delta * 1.3 - 0.3)),
        )
        .into_any_element()
    };

    gpui_base::Progress::new(self.id)
      .value(self.progress)
      .indeterminate(self.indeterminate)
      .when_some(self.label, |this, label| this.accessibility_label(label))
      .relative()
      .w_full()
      .h(px(height))
      .overflow_hidden()
      .rounded(Radius::Full.px())
      .bg(palette.surface_active)
      .child(indicator)
  }
}

/// How much of the bar a percentage fills, from 0 to 1.
fn fraction(progress: f32) -> f32 {
  if progress.is_nan() {
    return 0.0;
  }
  progress.clamp(0.0, 100.0) / 100.0
}

#[cfg(test)]
mod tests {
  use super::fraction;

  #[test]
  fn the_filled_fraction_stays_between_zero_and_one() {
    assert_eq!(fraction(50.0), 0.5);
    assert_eq!(fraction(-10.0), 0.0);
    assert_eq!(fraction(250.0), 1.0);
    assert_eq!(
      fraction(f32::NAN),
      0.0,
      "a done / total with no total shows empty"
    );
  }
}
