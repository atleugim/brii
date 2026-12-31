//! VideoThumbnail: a still of a video with a button that plays it, its length, and how much has
//! been watched.

use std::rc::Rc;

use gpui::{
  App, ElementId, ImageSource, IntoElement, ObjectFit, RenderOnce, SharedString, Window, div, img,
  prelude::*, px, relative,
};

use crate::components::focus::focus_ring;
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type PlayHandler = Rc<dyn Fn(&mut Window, &mut App)>;

const BAR_HEIGHT: f32 = 4.0;

/// A video's still, as wide as its place and 16:9, that is one button: a press, Enter or Space
/// calls [`VideoThumbnail::on_play`]. A round play mark sits in the middle, the length in a
/// corner, and a bar along the bottom shows how much has been watched.
///
/// Assistive technology hears it as "Play" and the title, with the length in words, as in
/// "Play Product tour", "1 minute, 23 seconds".
#[derive(IntoElement)]
pub struct VideoThumbnail {
  id: ElementId,
  title: SharedString,
  source: Option<ImageSource>,
  length: Option<u32>,
  watched: Option<u32>,
  on_play: Option<PlayHandler>,
}

impl VideoThumbnail {
  /// `title` names the video, for assistive technology.
  pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
    Self {
      id: id.into(),
      title: title.into(),
      source: None,
      length: None,
      watched: None,
      on_play: None,
    }
  }

  /// The still. Until it loads, or if it can't, the play mark shows on a plain surface.
  pub fn source(mut self, source: impl Into<ImageSource>) -> Self {
    self.source = Some(source.into());
    self
  }

  /// How long the video is, in seconds, shown as "1:23".
  pub fn length(mut self, seconds: u32) -> Self {
    self.length = Some(seconds);
    self
  }

  /// How far into the video the person has watched, in seconds. With a length it draws a bar.
  pub fn watched(mut self, seconds: u32) -> Self {
    self.watched = Some(seconds);
    self
  }

  pub fn on_play(mut self, on_play: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_play = Some(Rc::new(on_play));
    self
  }
}

/// "0:07", "1:23", "1:02:03".
pub(crate) fn clock(seconds: u32) -> String {
  let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
  if hours > 0 {
    format!("{hours}:{minutes:02}:{seconds:02}")
  } else {
    format!("{minutes}:{seconds:02}")
  }
}

/// "1 minute, 23 seconds": the length as it is said, not as a clock reads.
pub(crate) fn spoken(seconds: u32) -> String {
  let parts = [
    (seconds / 3600, "hour"),
    (seconds / 60 % 60, "minute"),
    (seconds % 60, "second"),
  ];
  let said: Vec<String> = parts
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, unit)| {
      let plural = if count == 1 { "" } else { "s" };
      format!("{count} {unit}{plural}")
    })
    .collect();
  if said.is_empty() {
    "0 seconds".into()
  } else {
    said.join(", ")
  }
}

impl RenderOnce for VideoThumbnail {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    // A dark wash that reads on any still, in either theme.
    let scrim = gpui::black().opacity(0.6);
    let still = self.source.map(|source| {
      let mut still = img(source);
      // GPUI keeps an image's loading state only under an id of its own.
      still.interactivity().element_id = Some("still".into());
      still
        .absolute()
        .inset_0()
        .size_full()
        .rounded(Radius::Large.px())
        .object_fit(ObjectFit::Cover)
    });
    let play = div()
      .absolute()
      .inset_0()
      .flex()
      .items_center()
      .justify_center()
      .child(
        div()
          .size(px(48.0))
          .rounded(Radius::Full.px())
          .flex()
          .items_center()
          .justify_center()
          .bg(scrim)
          .child(
            icon(IconName::Play)
              .size(IconSize::Base)
              .color(gpui::white()),
          ),
      );
    let watched = self
      .length
      .zip(self.watched)
      .filter(|(length, _)| *length > 0)
      .map(|(length, watched)| {
        let share = (watched.min(length) as f32 / length as f32).clamp(0.0, 1.0);
        // A pill inside the edge: GPUI clips to a rectangle, so a bar along the rounded bottom
        // would stick out at the corners.
        div()
          .absolute()
          .left(Space::Small200.px())
          .right(Space::Small200.px())
          .bottom(Space::Small200.px())
          .h(px(BAR_HEIGHT))
          .rounded(Radius::Full.px())
          .bg(scrim)
          .child(
            div()
              .h_full()
              .w(relative(share))
              .rounded(Radius::Full.px())
              .bg(palette.brand),
          )
      });
    // Above the bar when there is one.
    let length_bottom = if watched.is_some() {
      Space::Small200.px() + px(BAR_HEIGHT) + Space::Small400.px()
    } else {
      Space::Small200.px()
    };
    let length = self.length.map(|seconds| {
      div()
        .absolute()
        .bottom(length_bottom)
        .right(Space::Small200.px())
        .px(Space::Small400.px())
        .rounded(Radius::Small.px())
        .bg(scrim)
        .text_size(TextSize::Small.px())
        .line_height(TextSize::Small.line_height())
        .text_color(gpui::white())
        .child(readable_once("length", clock(seconds).into()))
    });

    let ring = palette.focus_ring;
    gpui_base::Button::new(self.id)
      .accessibility_label(SharedString::from(format!("Play {}", self.title)))
      .when_some(self.length, |this, seconds| {
        this.aria_description(SharedString::from(spoken(seconds)))
      })
      .when_some(self.on_play, |this, on_play| {
        this.on_click(move |_, window, cx| on_play(window, cx))
      })
      .relative()
      .w_full()
      .aspect_ratio(16.0 / 9.0)
      .overflow_hidden()
      .rounded(Radius::Large.px())
      // Light enough in either theme for the dark play mark to read before a still loads.
      .bg(palette.surface_active)
      .cursor_pointer()
      .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
      .children(still)
      .child(play)
      .children(length)
      .children(watched)
  }
}

#[cfg(test)]
mod tests {
  use super::{clock, spoken};

  #[test]
  fn a_length_reads_as_a_clock() {
    assert_eq!(clock(7), "0:07");
    assert_eq!(clock(83), "1:23");
    assert_eq!(clock(3723), "1:02:03");
  }

  #[test]
  fn a_length_is_said_in_words() {
    assert_eq!(spoken(83), "1 minute, 23 seconds");
    assert_eq!(spoken(3600), "1 hour");
    assert_eq!(spoken(61), "1 minute, 1 second");
    assert_eq!(spoken(0), "0 seconds");
  }
}
