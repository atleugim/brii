//! MediaCard: a card that pairs a picture or a video with a title, a few lines about it and what
//! the person can do next, such as a tip or a feature to try.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, FontWeight, ImageSource, IntoElement, ObjectFit, RenderOnce, Role,
  SharedString, Window, div, img, prelude::*, px, relative,
};
use gpui_base::TestSupportExt as _;

use crate::components::focus::focus_ring;
use crate::components::text::{readable_heading, readable_once};
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a [`MediaCard`] shows beside its text.
enum Media {
  Image {
    source: ImageSource,
    alt: SharedString,
  },
  Element(AnyElement),
}

/// A card with media beside its text, or above it when [`MediaCard::portrait`]: a title, a
/// description and a row of actions, such as a [`Button`](super::Button) or two.
/// [`MediaCard::on_dismiss`] adds a close button in the corner.
///
/// ```ignore
/// MediaCard::new("tour")
///   .title("Get to know the editor")
///   .description("A two-minute tour of the tools you will use most.")
///   .media(VideoThumbnail::new("tour-video", "Editor tour").length(124).on_play(play))
///   .actions([Button::new("start", "Start the tour").into_any_element()])
///   .on_dismiss(|_, _| {})
/// ```
#[derive(IntoElement)]
pub struct MediaCard {
  id: ElementId,
  title: SharedString,
  description: Option<SharedString>,
  media: Option<Media>,
  actions: Vec<AnyElement>,
  portrait: bool,
  on_dismiss: Option<DismissHandler>,
}

impl MediaCard {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      title: SharedString::default(),
      description: None,
      media: None,
      actions: Vec::new(),
      portrait: false,
      on_dismiss: None,
    }
  }

  /// The card's heading.
  pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    self.title = title.into();
    self
  }

  /// A few lines under the title.
  pub fn description(mut self, description: impl Into<SharedString>) -> Self {
    self.description = Some(description.into());
    self
  }

  /// A picture, cropped to fill the media's place. Assistive technology names it by `alt`; give
  /// an empty one for a picture that only decorates.
  pub fn image(mut self, source: impl Into<ImageSource>, alt: impl Into<SharedString>) -> Self {
    self.media = Some(Media::Image {
      source: source.into(),
      alt: alt.into(),
    });
    self
  }

  /// Any element as the media, such as a [`VideoThumbnail`](super::VideoThumbnail).
  pub fn media(mut self, media: impl IntoElement) -> Self {
    self.media = Some(Media::Element(media.into_any_element()));
    self
  }

  /// Buttons under the description, in the order given.
  pub fn actions(mut self, actions: impl IntoIterator<Item = AnyElement>) -> Self {
    self.actions.extend(actions);
    self
  }

  /// Puts the media above the text, for a narrow place. Beside it by default.
  pub fn portrait(mut self, portrait: bool) -> Self {
    self.portrait = portrait;
    self
  }

  /// Adds a close button in the corner, which assistive technology hears as "Dismiss".
  pub fn on_dismiss(mut self, on_dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_dismiss = Some(Rc::new(on_dismiss));
    self
  }
}

impl RenderOnce for MediaCard {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let portrait = self.portrait;
    let media = self.media.map(|media| {
      let media = match media {
        Media::Image { source, alt } => {
          let mut picture = img(source);
          // GPUI keeps an image's loading state only under an id of its own.
          picture.interactivity().element_id = Some("picture".into());
          let mark = move || {
            div()
              .size_full()
              .flex()
              .items_center()
              .justify_center()
              .child(
                icon(IconName::Image)
                  .size(IconSize::Large)
                  .color(palette.text_secondary),
              )
              .into_any_element()
          };
          div()
            .id("media")
            .test_support()
            .when(!alt.is_empty(), |this| {
              this.role(Role::Image).aria_label(alt)
            })
            .w_full()
            .aspect_ratio(16.0 / 9.0)
            .rounded(Radius::Large.px())
            .bg(palette.surface_sunken)
            .child(
              picture
                .size_full()
                .rounded(Radius::Large.px())
                .object_fit(ObjectFit::Cover)
                .with_loading(mark)
                .with_fallback(mark),
            )
            .into_any_element()
        }
        Media::Element(element) => element,
      };
      div()
        .flex_none()
        .map(|this| {
          if portrait {
            this.w_full()
          } else {
            this.w(relative(0.4)).min_w(px(160.0))
          }
        })
        .child(media)
    });

    let text = div()
      .flex_1()
      .min_w_0()
      .flex()
      .flex_col()
      .items_start()
      .gap(Space::Small200.px())
      // Room for the close button, so a long title does not run under it.
      .when(self.on_dismiss.is_some(), |this| this.pr(px(28.0)))
      .child(
        div()
          .text_size(TextSize::Large.px())
          .line_height(TextSize::Large.line_height())
          .font_weight(FontWeight::SEMIBOLD)
          .text_color(palette.text)
          .child(readable_heading("title", self.title)),
      )
      .children(self.description.map(|description| {
        div()
          .text_size(TextSize::Base.px())
          .line_height(TextSize::Base.line_height())
          .text_color(palette.text_secondary)
          .child(readable_once("description", description))
      }))
      .when(!self.actions.is_empty(), |this| {
        this.child(
          div()
            .mt(Space::Small200.px())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Space::Small200.px())
            .children(self.actions),
        )
      });

    let dismiss = self.on_dismiss.map(|on_dismiss| {
      let (ring, hover) = (palette.focus_ring, palette.surface_hover);
      gpui_base::Button::new("dismiss")
        .accessibility_label("Dismiss")
        .on_click(move |_, window, cx| on_dismiss(window, cx))
        // Over the media: a click must not reach a video's play button, but the wheel still scrolls.
        .block_mouse_except_scroll()
        .absolute()
        // Over the picture in a portrait card, inside its corner.
        .map(|this| {
          let inset = if portrait {
            Space::Base.px() + Space::Small200.px()
          } else {
            Space::Small200.px()
          };
          this.top(inset).right(inset)
        })
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(Radius::Full.px())
        // On the surface, so it reads over a picture in a portrait card too.
        .bg(palette.surface)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
        .child(
          icon(IconName::Close)
            .size(IconSize::Small)
            .color(palette.text_secondary),
        )
    });

    div()
      .id(self.id)
      .relative()
      .w_full()
      .flex()
      .when(portrait, |this| this.flex_col())
      .when(!portrait, |this| this.items_center())
      .gap(Space::Large100.px())
      .p(Space::Base.px())
      .rounded(Radius::Large.px())
      .border_1()
      .border_color(palette.border)
      .bg(palette.surface)
      .children(media)
      .child(text)
      .children(dismiss)
  }
}
