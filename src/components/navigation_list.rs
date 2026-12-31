//! NavigationList: the places of an app in a side column, grouped in sections.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString, Window, div,
  prelude::*, px,
};
use gpui_base::TestSupportExt as _;

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::text::readable_heading;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

const ROW_HEIGHT: f32 = 32.0;
const NESTED_INDENT: f32 = 16.0;

/// One place in a [`NavigationList`]: the value the app keeps and the label the person reads.
#[derive(Debug, Clone)]
pub struct NavigationItem {
  value: SharedString,
  label: SharedString,
  icon: Option<IconName>,
  badge: Option<SharedString>,
  disabled: bool,
  children: Vec<NavigationItem>,
}

impl NavigationItem {
  pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    Self {
      value: value.into(),
      label: label.into(),
      icon: None,
      badge: None,
      disabled: false,
      children: Vec::new(),
    }
  }

  pub fn icon(mut self, icon: IconName) -> Self {
    self.icon = Some(icon);
    self
  }

  /// A short count at the end of the row, such as the orders waiting.
  pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
    self.badge = Some(badge.into());
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Places under this one, shown indented while this place or one at any depth under it is
  /// selected.
  pub fn children(mut self, children: impl IntoIterator<Item = NavigationItem>) -> Self {
    self.children = children.into_iter().collect();
    self
  }

  /// Whether `value` is this place or one at any depth under it.
  fn holds(&self, value: &SharedString) -> bool {
    &self.value == value || self.children.iter().any(|child| child.holds(value))
  }
}

/// A group of places in a [`NavigationList`], under an optional title.
#[derive(Debug, Clone, Default)]
pub struct NavigationSection {
  title: Option<SharedString>,
  items: Vec<NavigationItem>,
}

impl NavigationSection {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    self.title = Some(title.into());
    self
  }

  pub fn items(mut self, items: impl IntoIterator<Item = NavigationItem>) -> Self {
    self.items = items.into_iter().collect();
    self
  }
}

/// The places of an app, a row each, in sections. The app keeps which one is selected:
///
/// ```ignore
/// NavigationList::new("main")
///   .section(NavigationSection::new().items([
///     NavigationItem::new("home", "Home").icon(IconName::Inbox),
///     NavigationItem::new("orders", "Orders").badge("12").children([
///       NavigationItem::new("drafts", "Drafts"),
///     ]),
///   ]))
///   .selected("orders")
///   .on_select(|value, window, cx| {})
/// ```
///
/// Each row is a button Tab reaches. Assistive technology hears a navigation, each section title
/// as a heading, and the selected place as selected.
#[derive(IntoElement)]
pub struct NavigationList {
  id: ElementId,
  label: SharedString,
  sections: Vec<NavigationSection>,
  selected: Option<SharedString>,
  on_select: Option<SelectHandler>,
}

impl NavigationList {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      label: SharedString::new_static("Main"),
      sections: Vec::new(),
      selected: None,
      on_select: None,
    }
  }

  /// What the list is, for assistive technology. "Main" by default.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = label.into();
    self
  }

  pub fn section(mut self, section: NavigationSection) -> Self {
    self.sections.push(section);
    self
  }

  /// The value of the selected place.
  pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
    self.selected = Some(value.into());
    self
  }

  /// Called with the value of the place the person picked.
  pub fn on_select(
    mut self,
    on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_select = Some(Rc::new(on_select));
    self
  }
}

struct Rows {
  selected: Option<SharedString>,
  on_select: Option<SelectHandler>,
}

impl Rows {
  /// The row of `item` at `depth`, then the rows under it while it holds the selected place.
  fn rows(&self, item: &NavigationItem, depth: usize, out: &mut Vec<AnyElement>, cx: &App) {
    out.push(self.row(item, depth, cx));
    if self
      .selected
      .as_ref()
      .is_some_and(|value| item.holds(value))
    {
      for child in &item.children {
        self.rows(child, depth + 1, out, cx);
      }
    }
  }

  fn row(&self, item: &NavigationItem, depth: usize, cx: &App) -> AnyElement {
    let nested = depth > 0;
    let palette = *Theme::palette(cx);
    let selected = self.selected.as_ref() == Some(&item.value);
    let (ring, hover) = (palette.focus_ring, palette.surface_hover);
    let value = item.value.clone();
    let on_select = self.on_select.clone();
    // A pair id, so a place named like a fixed child, such as the section's "title", never
    // shares its id.
    gpui_base::Button::new(ElementId::from((item.value.clone(), 0usize)))
      .accessibility_label(item.label.clone())
      // The label replaces what the row holds, so the badge is said as the description.
      .when_some(item.badge.clone(), |this, badge| {
        this.aria_description(badge)
      })
      .aria_selected(selected)
      .disabled(item.disabled)
      .when_some(on_select, |this, on_select| {
        this.on_click(move |_, window, cx| on_select(&value, window, cx))
      })
      .flex()
      .items_center()
      .gap(Space::Small300.px())
      .h(px(ROW_HEIGHT))
      .pr(Space::Small200.px())
      // A nested row starts where its parent's label does.
      .pl(if nested {
        Space::Small200.px()
          + IconSize::Base.px()
          + Space::Small300.px()
          + px(NESTED_INDENT * (depth - 1) as f32)
      } else {
        Space::Small200.px()
      })
      .rounded(Radius::Base.px())
      .text_size(TextSize::Base.px())
      .text_color(if selected {
        palette.text
      } else {
        palette.text_secondary
      })
      .font_weight(if selected {
        FontWeight::SEMIBOLD
      } else {
        FontWeight::MEDIUM
      })
      .when(selected, |this| this.bg(palette.selection))
      .when(!selected && !item.disabled, |this| {
        this.hover(move |style| style.bg(hover))
      })
      .cursor_pointer()
      .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
      .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY).cursor_default()))
      .when_some(item.icon.filter(|_| !nested), |this, name| {
        this.child(icon(name).size(IconSize::Base).color(if selected {
          palette.text
        } else {
          palette.text_secondary
        }))
      })
      .child(
        div()
          .flex_1()
          .min_w_0()
          .overflow_hidden()
          .whitespace_nowrap()
          .text_ellipsis()
          .child(item.label.clone()),
      )
      .when_some(item.badge.clone(), |this, badge| {
        this.child(
          div()
            .px(Space::Small400.px())
            .rounded(Radius::Full.px())
            .bg(palette.surface_active)
            .text_size(TextSize::Small.px())
            .line_height(TextSize::Small.line_height())
            .text_color(palette.text)
            .child(badge),
        )
      })
      .into_any_element()
  }
}

impl RenderOnce for NavigationList {
  fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let rows = Rows {
      selected: self.selected,
      on_select: self.on_select,
    };

    let sections = self.sections.into_iter().enumerate().map(|(ix, section)| {
      let mut column = div()
        .id(("section", ix))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .when(ix > 0, |this| this.pt(Space::Base.px()));
      if let Some(title) = section.title {
        column = column.child(
          div()
            .px(Space::Small200.px())
            .pb(Space::Small400.px())
            .text_size(TextSize::Small.px())
            .line_height(TextSize::Small.line_height())
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(palette.text_secondary)
            .child(readable_heading("title", title)),
        );
      }
      let mut drawn = Vec::new();
      for item in &section.items {
        rows.rows(item, 0, &mut drawn, cx);
      }
      column = column.children(drawn);
      column
    });

    div()
      .id(self.id)
      .test_support()
      .role(Role::Navigation)
      .aria_label(self.label)
      .flex()
      .flex_col()
      .children(sections)
  }
}
