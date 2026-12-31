//! DropZone: an area that takes files dropped on it, or picked from the system's file dialog.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
  App, ElementId, ExternalPaths, FontWeight, IntoElement, PathPromptOptions, RenderOnce,
  SharedString, Window, div, prelude::*, px,
};

use crate::components::checkbox::focus_visible;
use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// The files a drop or a pick brought: those the zone accepts and those it turned away, by kind
/// or because it takes one file and more came.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DroppedFiles {
  pub accepted: Vec<PathBuf>,
  pub rejected: Vec<PathBuf>,
}

type DropHandler = Rc<dyn Fn(&DroppedFiles, &mut Window, &mut App)>;

/// An area to drop files on. A press, Enter or Space opens the system's file dialog instead, so
/// it works without a pointer too.
///
/// ```ignore
/// DropZone::new("images")
///   .label("Product images")
///   .hint("PNG or JPG")
///   .accept(["png", "jpg", "jpeg"])
///   .multiple(true)
///   .on_drop(|files, _, _| upload(&files.accepted))
/// ```
#[derive(IntoElement)]
pub struct DropZone {
  id: ElementId,
  label: SharedString,
  hint: Option<SharedString>,
  accept: Vec<SharedString>,
  multiple: bool,
  disabled: bool,
  on_drop: Option<DropHandler>,
}

impl DropZone {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      label: "Add files".into(),
      hint: None,
      accept: Vec::new(),
      multiple: false,
      disabled: false,
      on_drop: None,
    }
  }

  /// What to drop, inside the zone and for assistive technology; "Add files" unless set.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = label.into();
    self
  }

  /// A line under the label, such as the kinds of file the zone takes.
  pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
    self.hint = Some(hint.into());
    self
  }

  /// The file extensions the zone takes, without the dot, in any case. With none, it takes any
  /// file.
  pub fn accept<S: Into<SharedString>>(mut self, extensions: impl IntoIterator<Item = S>) -> Self {
    self.accept = extensions.into_iter().map(Into::into).collect();
    self
  }

  /// Whether it takes more than one file at a time.
  pub fn multiple(mut self, multiple: bool) -> Self {
    self.multiple = multiple;
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  pub fn on_drop(
    mut self,
    on_drop: impl Fn(&DroppedFiles, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_drop = Some(Rc::new(on_drop));
    self
  }
}

/// `paths` split into the ones a zone taking `accept` kinds, one or `multiple`, keeps.
pub(crate) fn sort(paths: &[PathBuf], accept: &[SharedString], multiple: bool) -> DroppedFiles {
  let takes = |path: &Path| {
    accept.is_empty()
      || path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
          accept
            .iter()
            .any(|accepted| accepted.eq_ignore_ascii_case(extension))
        })
  };
  let mut files = DroppedFiles::default();
  for path in paths {
    if takes(path) && (multiple || files.accepted.is_empty()) {
      files.accepted.push(path.clone());
    } else {
      files.rejected.push(path.clone());
    }
  }
  files
}

impl RenderOnce for DropZone {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let disabled = self.disabled;
    let (focus, enabled) = window
      .use_keyed_state((self.id.clone(), "zone"), cx, |_, cx| {
        (cx.focus_handle(), Rc::new(Cell::new(true)))
      })
      .read(cx)
      .clone();
    // Whether the zone takes files now, for a dialog that was opened before it was disabled.
    enabled.set(!disabled);
    let focused = focus_visible(&focus, window);
    let take = {
      let (accept, multiple, on_drop) = (self.accept.clone(), self.multiple, self.on_drop.clone());
      move |paths: &[PathBuf], window: &mut Window, cx: &mut App| {
        if let Some(on_drop) = &on_drop {
          on_drop(&sort(paths, &accept, multiple), window, cx);
        }
      }
    };
    let pick = {
      let (take, multiple, enabled) = (take.clone(), self.multiple, enabled.clone());
      move |window: &mut Window, cx: &mut App| {
        let picked = cx.prompt_for_paths(PathPromptOptions {
          files: true,
          directories: false,
          multiple,
          // GPUI puts this on the dialog's confirm button; the system's own word fits there.
          prompt: None,
        });
        let (take, enabled) = (take.clone(), enabled.clone());
        window
          .spawn(cx, async move |cx| {
            if let Ok(Ok(Some(paths))) = picked.await
              && enabled.get()
            {
              cx.update(|window, cx| take(&paths, window, cx)).ok();
            }
          })
          .detach();
      }
    };
    let (brand, hover) = (palette.brand, palette.surface_hover);

    gpui_base::Button::new(self.id)
      .track_focus(&focus)
      .disabled(disabled)
      .accessibility_label(self.label.clone())
      .when_some(self.hint.clone(), |this, hint| this.aria_description(hint))
      .when(!disabled, |this| {
        this
          .on_click(move |_, window, cx| pick(window, cx))
          .on_drop(move |paths: &ExternalPaths, window, cx| take(paths.paths(), window, cx))
          .drag_over::<ExternalPaths>(move |style, _, _, _| {
            style.border_color(brand).bg(brand.opacity(0.06))
          })
          .cursor_pointer()
          .hover(move |style| style.bg(hover))
      })
      .w_full()
      .min_h(px(120.0))
      .flex()
      .flex_col()
      .items_center()
      .justify_center()
      .gap(Space::Small300.px())
      .p(Space::Large200.px())
      .rounded(Radius::Large.px())
      .border_2()
      .border_dashed()
      .border_color(palette.border_strong)
      .bg(palette.surface)
      .when(focused, |this| {
        this.shadow(vec![focus_ring(palette.focus_ring)])
      })
      .when(disabled, |this| this.opacity(DISABLED_OPACITY))
      .child(
        icon(IconName::Upload)
          .size(IconSize::Large)
          .color(palette.text_secondary),
      )
      .child(
        div()
          .text_size(TextSize::Base.px())
          .line_height(TextSize::Base.line_height())
          .font_weight(FontWeight::MEDIUM)
          .text_color(palette.text)
          .child(readable_once("label", self.label)),
      )
      .children(self.hint.map(|hint| {
        div()
          .text_size(TextSize::Small.px())
          .line_height(TextSize::Small.line_height())
          .text_color(palette.text_secondary)
          .child(readable_once("hint", hint))
      }))
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use super::sort;

  fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
  }

  #[test]
  fn a_zone_keeps_the_kinds_it_takes_in_any_case() {
    let files = sort(
      &paths(&["a.PNG", "b.pdf", "c.jpg"]),
      &["png".into(), "jpg".into()],
      true,
    );
    assert_eq!(files.accepted, paths(&["a.PNG", "c.jpg"]));
    assert_eq!(files.rejected, paths(&["b.pdf"]));
  }

  #[test]
  fn a_zone_for_one_file_turns_the_rest_away() {
    let files = sort(&paths(&["a.png", "b.png"]), &[], false);
    assert_eq!(files.accepted, paths(&["a.png"]));
    assert_eq!(files.rejected, paths(&["b.png"]));
  }

  #[test]
  fn a_zone_without_kinds_takes_any_file() {
    let files = sort(&paths(&["notes", "a.txt"]), &[], true);
    assert_eq!(files.accepted, paths(&["notes", "a.txt"]));
    assert!(files.rejected.is_empty());
  }
}
