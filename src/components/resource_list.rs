//! ResourceList: an app's records, such as customers or products, as a list of rows the person
//! can open, or pick and act on together.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce, Role, SharedString, Window, div,
  prelude::*, px,
};
use gpui_base::TestSupportExt as _;

use crate::components::focus::focus_ring;
use crate::components::selection::{self, Names, Selection};
use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

type OpenHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// One record of a [`ResourceList`]: its name, lines about it, and a picture.
#[derive(IntoElement)]
pub struct ResourceItem {
  name: SharedString,
  details: Vec<SharedString>,
  media: Option<AnyElement>,
  on_open: Option<OpenHandler>,
}

impl ResourceItem {
  /// The record's name, as people call it: what its row shows first, and what its box is named
  /// for, as in "Select Mae Jemison".
  pub fn new(name: impl Into<SharedString>) -> Self {
    Self {
      name: name.into(),
      details: Vec::new(),
      media: None,
      on_open: None,
    }
  }

  /// A line under the name, such as a place or a total. Call it again for more lines.
  pub fn details(mut self, details: impl Into<SharedString>) -> Self {
    self.details.push(details.into());
    self
  }

  /// A picture at the start of the row, such as an [`Avatar`](super::Avatar) or a
  /// [`Thumbnail`](super::Thumbnail).
  pub fn media(mut self, media: impl IntoElement) -> Self {
    self.media = Some(media.into_any_element());
    self
  }

  /// Makes the name a button that opens the record.
  pub fn on_open(mut self, on_open: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_open = Some(Rc::new(on_open));
    self
  }
}

impl RenderOnce for ResourceItem {
  fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let name = div()
      .text_size(TextSize::Base.px())
      .line_height(TextSize::Base.line_height())
      .font_weight(FontWeight::MEDIUM)
      .text_color(palette.text)
      .child(readable_once("name", self.name.clone()));
    let name = match self.on_open {
      Some(on_open) => {
        let ring = palette.focus_ring;
        gpui_base::Button::new("open")
          .accessibility_label(self.name)
          .on_click(move |_, window, cx| on_open(window, cx))
          .cursor_pointer()
          .rounded(Radius::Small.px())
          .hover(|style| style.underline())
          .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
          .child(name)
          .into_any_element()
      }
      None => name.into_any_element(),
    };
    div()
      .flex_1()
      .min_w_0()
      .flex()
      .items_center()
      .gap(Space::Base.px())
      .children(self.media)
      .child(
        div()
          .flex_1()
          .min_w_0()
          .flex()
          .flex_col()
          .items_start()
          .gap(Space::Small500.px())
          .child(name)
          .children(self.details.into_iter().enumerate().map(|(ix, line)| {
            div()
              .id(("details", ix))
              .text_size(TextSize::Small.px())
              .line_height(TextSize::Small.line_height())
              .text_color(palette.text_secondary)
              .child(readable_once("line", line))
          })),
      )
  }
}

/// A list of an app's records in a box, under a header that counts them. Each row shows a
/// [`ResourceItem`].
///
/// With [`ResourceList::on_select`] each row starts with a box that picks it, and the header with
/// one that picks them all. While any are picked, the header says how many and holds
/// [`ResourceList::bulk_actions`] in place of the count. The app owns which rows are picked, by
/// their place in the items given, and passes back the set it hears.
///
/// ```ignore
/// ResourceList::new("customers")
///   .resource_name("customer", "customers")
///   .filters(Filters::new("customer-filters", &self.query))
///   .items([
///     ResourceItem::new("Mae Jemison").details("Decatur, USA").media(Avatar::new("mae", "Mae Jemison")),
///     ResourceItem::new("Ellen Ochoa").details("Los Angeles, USA"),
///   ])
///   .selected(self.picked.clone())
///   .on_select(cx.listener(|this, picked: &Vec<usize>, _, cx| {
///     this.picked = picked.clone();
///     cx.notify();
///   }))
/// ```
#[derive(IntoElement)]
pub struct ResourceList {
  id: ElementId,
  names: Names,
  items: Vec<ResourceItem>,
  selection: Selection,
  filters: Option<AnyElement>,
  actions: Vec<AnyElement>,
  empty: Option<AnyElement>,
}

impl ResourceList {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      names: Names::new("item", "items"),
      items: Vec::new(),
      selection: Selection::default(),
      filters: None,
      actions: Vec::new(),
      empty: None,
    }
  }

  /// What one record and several are, as in "Showing 3 customers". Item and items by default.
  pub fn resource_name(mut self, one: &str, many: &str) -> Self {
    self.names = Names::new(one, many);
    self
  }

  pub fn items(mut self, items: impl IntoIterator<Item = ResourceItem>) -> Self {
    self.items.extend(items);
    self
  }

  /// The items picked, by their place in the items given.
  pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
    self.selection.selected(selected);
    self
  }

  /// Called with the whole set of items picked after a press. Without it items cannot be picked.
  pub fn on_select(
    mut self,
    on_select: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.selection.on_select(on_select);
    self
  }

  /// Buttons that act on the picked items, shown in the header while any are picked.
  pub fn bulk_actions(mut self, actions: impl IntoIterator<Item = AnyElement>) -> Self {
    self.selection.bulk_actions(actions);
    self
  }

  /// A search and filter bar over the list, such as [`Filters`](super::Filters).
  pub fn filters(mut self, filters: impl IntoElement) -> Self {
    self.filters = Some(filters.into_any_element());
    self
  }

  /// Controls at the end of the header, such as a [`Select`](super::Select) that sorts.
  pub fn actions(mut self, actions: impl IntoIterator<Item = AnyElement>) -> Self {
    self.actions.extend(actions);
    self
  }

  /// What shows in place of the rows when there are none, such as an
  /// [`EmptyState`](super::EmptyState). By default a line says no records were found.
  pub fn empty(mut self, empty: impl IntoElement) -> Self {
    self.empty = Some(empty.into_any_element());
    self
  }
}

impl RenderOnce for ResourceList {
  fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let total = self.items.len();
    let on_select = self.selection.handler();
    let picked = self.selection.picked(total);
    let bulk_actions = self.selection.take_bulk_actions();

    let count: AnyElement = if picked.is_empty() {
      div()
        .text_size(TextSize::Small.px())
        .text_color(palette.text_secondary)
        .child(readable_once(
          "count",
          SharedString::from(format!("Showing {}", self.names.count(total))),
        ))
        .into_any_element()
    } else {
      selection::summary(picked.len(), bulk_actions, cx).into_any_element()
    };
    let header = div()
      .flex()
      .items_center()
      .gap(Space::Base.px())
      .min_h(px(44.0))
      .px(Space::Base.px())
      .py(Space::Small400.px())
      .bg(palette.surface_sunken)
      .when_some(on_select.clone(), |this, on_select| {
        this.child(selection::select_all(
          &picked,
          total,
          &self.names,
          on_select,
        ))
      })
      .child(div().flex_1().min_w_0().child(count))
      .children(self.actions);

    let rows = self.items.into_iter().enumerate().map(|(ix, item)| {
      let is_picked = picked.contains(ix);
      let name = item.name.clone();
      div()
        .id(("item", ix))
        .test_support()
        .role(Role::ListItem)
        .when(on_select.is_some(), |this| this.aria_selected(is_picked))
        .flex()
        .items_center()
        .gap(Space::Base.px())
        .px(Space::Base.px())
        .py(Space::Small200.px())
        .border_t_1()
        .border_color(palette.border)
        .when(is_picked, |this| this.bg(palette.selection))
        .when_some(on_select.clone(), |this, on_select| {
          this.child(selection::select_one(ix, &name, &picked, on_select))
        })
        .child(item)
    });
    let empty = (total == 0).then(|| {
      self.empty.unwrap_or_else(|| {
        div()
          .px(Space::Base.px())
          .py(Space::LARGE.px())
          .border_t_1()
          .border_color(palette.border)
          .flex()
          .justify_center()
          .text_color(palette.text_secondary)
          .child(readable_once(
            "empty",
            SharedString::from(format!("No {} found", self.names.many)),
          ))
          .into_any_element()
      })
    });

    // The list's id is on its outer box, so every text and box inside, the header's too, is told
    // apart from another list's.
    div()
      .id(self.id)
      .w_full()
      .overflow_hidden()
      .rounded(Radius::Large.px())
      .border_1()
      .border_color(palette.border)
      .bg(palette.surface)
      .text_size(TextSize::Base.px())
      .text_color(palette.text)
      .children(self.filters.map(|filters| {
        div()
          .p(Space::Small200.px())
          .border_b_1()
          .border_color(palette.border)
          .child(filters)
      }))
      .child(header)
      .child(
        div()
          .id("list")
          .test_support()
          .role(Role::List)
          .aria_label(SharedString::from(self.names.many.to_string()))
          .children(rows),
      )
      .children(empty)
  }
}
