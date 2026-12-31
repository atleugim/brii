//! Tree: nested items, such as folders and files, that open and close.

use gpui::{
  App, Entity, Focusable as _, IntoElement, Refineable as _, RenderOnce, Role, SharedString,
  StyleRefinement, Window, div, prelude::*, px,
};
use gpui_base::{TestSupportExt as _, TreeState};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

const ROW_HEIGHT: f32 = 28.0;
const INDENT: f32 = 16.0;

/// Nested items around a [`TreeState`] the caller owns, which holds the items, which ones are
/// open and which is selected:
///
/// ```ignore
/// let files = cx.new(|cx| {
///   TreeState::new(cx).items([TreeItem::new("src", "src")
///     .expanded(true)
///     .children([TreeItem::new("src/lib.rs", "lib.rs")])])
/// });
/// // In render, with a height, since only the rows in view are drawn:
/// Tree::new(&files).h(px(240.0))
/// ```
///
/// The tree is one stop for Tab. Up and Down move the selection, Right opens a folder and Left
/// closes it, and a click selects a row and opens or closes a folder. Subscribe to the state for
/// `TreeEvent` to hear a folder open or close, and read `selected_item` for the selection.
/// Assistive technology hears a tree of items, each folder as open or closed, inside a group
/// named by [`Tree::label`]: gpui-base's tree takes no name of its own.
#[derive(IntoElement)]
pub struct Tree {
  state: Entity<TreeState>,
  label: Option<SharedString>,
  style: StyleRefinement,
}

impl Tree {
  pub fn new(state: &Entity<TreeState>) -> Self {
    Self {
      state: state.clone(),
      label: None,
      style: StyleRefinement::default(),
    }
  }

  /// What the tree holds, such as "Files", for assistive technology.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }
}

impl Styled for Tree {
  fn style(&mut self) -> &mut StyleRefinement {
    &mut self.style
  }
}

impl RenderOnce for Tree {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    // gpui-base's handle is no tab stop of its own; this sets it on the handle all clones share.
    let focus_handle = self.state.read(cx).focus_handle(cx).tab_stop(true);
    let focused = focus_handle.is_focused(window);
    let hover = palette.surface_hover;

    let tree = gpui_base::Tree::new(&self.state)
      .item(move |_, entry, state, _, _| {
        let selected = state.is_selected();
        let folder = entry.is_folder();
        let chevron = if entry.is_expanded() {
          IconName::ChevronDown
        } else {
          IconName::ChevronRight
        };
        div()
          .flex()
          .items_center()
          .gap(Space::Small400.px())
          .h(px(ROW_HEIGHT))
          .pl(Space::Small200.px() + px(INDENT * entry.depth() as f32))
          .pr(Space::Small200.px())
          .rounded(Radius::Base.px())
          .text_size(TextSize::Base.px())
          .text_color(palette.text)
          .when(selected, |this| this.bg(palette.selection))
          .when(!selected && !entry.is_disabled(), |this| {
            this.hover(move |style| style.bg(hover))
          })
          .when(entry.is_disabled(), |this| this.opacity(DISABLED_OPACITY))
          .when(!entry.is_disabled(), |this| this.cursor_pointer())
          // A leaf keeps the chevron's room, so labels at one depth line up.
          .child(
            div()
              .flex_none()
              .size(IconSize::Small.px())
              .when(folder, |this| {
                this.child(
                  icon(chevron)
                    .size(IconSize::Small)
                    .color(palette.text_secondary),
                )
              }),
          )
          .child(
            div()
              .flex_1()
              .min_w_0()
              .overflow_hidden()
              .whitespace_nowrap()
              .text_ellipsis()
              .child(entry.item().label.clone()),
          )
          .into_any_element()
      })
      // The rows fill the tree, so a tree given a height scrolls them in it.
      .list_style(StyleRefinement::default().size_full())
      .p(px(2.0))
      .rounded(Radius::Base.px())
      .size_full()
      .when(focused, |this| {
        this.shadow(vec![focus_ring(palette.focus_ring)])
      });
    let mut root = div()
      .id(("brii-tree", self.state.entity_id()))
      .test_support()
      .when_some(self.label, |this, label| {
        this.role(Role::Group).aria_label(label)
      })
      .child(tree);
    root.style().refine(&self.style);
    root
  }
}
