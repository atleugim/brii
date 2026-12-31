//! DataTable: rows of values under column headings, which can be sorted by a column.

use std::rc::Rc;

use gpui::{
  App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};
use gpui_base::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use crate::components::focus::focus_ring;
use crate::components::selection::{self, Names, Selection};
use crate::components::text::readable_once;
use crate::icons::{IconName, IconSize, icon};
use crate::theme::Theme;
use crate::tokens::{Radius, Space, TextSize};

/// Which way a sorted column runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
  Ascending,
  Descending,
}

impl SortDirection {
  /// The other way.
  pub fn flip(self) -> Self {
    match self {
      Self::Ascending => Self::Descending,
      Self::Descending => Self::Ascending,
    }
  }
}

/// A column of a [`DataTable`].
#[derive(Debug, Clone)]
pub struct DataColumn {
  heading: SharedString,
  numeric: bool,
  sortable: bool,
}

impl DataColumn {
  pub fn new(heading: impl Into<SharedString>) -> Self {
    Self {
      heading: heading.into(),
      numeric: false,
      sortable: false,
    }
  }

  /// Aligns the column to the right and uses figures of one width, for amounts and counts.
  pub fn numeric(mut self) -> Self {
    self.numeric = true;
    self
  }

  /// Makes the heading a button that asks to sort by this column.
  pub fn sortable(mut self) -> Self {
    self.sortable = true;
    self
  }
}

type SortHandler = Rc<dyn Fn(&(usize, SortDirection), &mut Window, &mut App)>;

/// A table of text values: a row of headings, then a row per item with a line between rows. The
/// app owns the order: pressing a sortable heading calls [`DataTable::on_sort`] with the column
/// and the direction asked for, and the app passes the rows back sorted.
///
/// ```ignore
/// DataTable::new("orders")
///   .columns([DataColumn::new("Order"), DataColumn::new("Total").numeric().sortable()])
///   .rows([["#1001", "$42.00"], ["#1002", "$18.50"]])
///   .sort(1, SortDirection::Descending)
/// ```
#[derive(IntoElement)]
pub struct DataTable {
  id: ElementId,
  label: Option<SharedString>,
  columns: Vec<DataColumn>,
  rows: Vec<Vec<SharedString>>,
  sort: Option<(usize, SortDirection)>,
  on_sort: Option<SortHandler>,
  /// Rows to pick, for [`IndexTable`](super::IndexTable).
  pub(crate) selection: Selection,
  pub(crate) names: Names,
}

impl DataTable {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      id: id.into(),
      label: None,
      columns: Vec::new(),
      rows: Vec::new(),
      sort: None,
      on_sort: None,
      selection: Selection::default(),
      names: Names::new("row", "rows"),
    }
  }

  /// What the table lists, for assistive technology.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  pub fn columns(mut self, columns: impl IntoIterator<Item = DataColumn>) -> Self {
    self.columns.extend(columns);
    self
  }

  /// The rows, a value per column.
  pub fn rows<R, V>(mut self, rows: impl IntoIterator<Item = R>) -> Self
  where
    R: IntoIterator<Item = V>,
    V: Into<SharedString>,
  {
    self.rows.extend(
      rows
        .into_iter()
        .map(|row| row.into_iter().map(Into::into).collect()),
    );
    self
  }

  /// The column the rows are sorted by, and which way.
  pub fn sort(mut self, column: usize, direction: SortDirection) -> Self {
    self.sort = Some((column, direction));
    self
  }

  pub fn on_sort(
    mut self,
    on_sort: impl Fn(&(usize, SortDirection), &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_sort = Some(Rc::new(on_sort));
    self
  }
}

impl RenderOnce for DataTable {
  fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let total = self.rows.len();
    let on_select = self.selection.handler();
    let picked = self.selection.picked(total);
    let bulk_actions = self.selection.take_bulk_actions();
    // A column of boxes goes first when rows can be picked.
    let offset = usize::from(on_select.is_some());
    let pick_cell = || {
      div()
        .flex_none()
        .w(px(44.0))
        .flex()
        .items_center()
        .justify_center()
    };
    let numeric: Vec<bool> = self.columns.iter().map(|column| column.numeric).collect();
    let cell = |div: gpui::Div, ix: usize| {
      div
        .flex_1()
        .min_w(px(80.0))
        .flex()
        .items_center()
        .px(Space::Base.px())
        .py(Space::Small200.px())
        .when(numeric.get(ix).copied().unwrap_or(false), |this| {
          this.justify_end()
        })
    };
    let headings = self.columns.iter().enumerate().map(|(ix, column)| {
      let sorted = self
        .sort
        .filter(|(sorted, _)| *sorted == ix)
        .map(|(_, direction)| direction);
      let content = div()
        .flex()
        .items_center()
        .gap(Space::Small400.px())
        .child(readable_once("heading", column.heading.clone()))
        .children(sorted.map(|direction| {
          icon(match direction {
            SortDirection::Ascending => IconName::ChevronUp,
            SortDirection::Descending => IconName::ChevronDown,
          })
          .size(IconSize::Small)
          .color(palette.text_secondary)
        }));
      let content = match (&self.on_sort, column.sortable) {
        (Some(on_sort), true) => {
          let on_sort = on_sort.clone();
          let next = sorted.map_or(SortDirection::Ascending, SortDirection::flip);
          let (ring, hover) = (palette.focus_ring, palette.surface_hover);
          gpui_base::Button::new("sort")
            .accessibility_label(format!("Sort by {}", column.heading))
            .on_click(move |_, window, cx| on_sort(&(ix, next), window, cx))
            .px(Space::Small400.px())
            .mx(-Space::Small400.px())
            .rounded(Radius::Small.px())
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.shadow(vec![focus_ring(ring)]))
            .child(content)
            .into_any_element()
        }
        _ => content.into_any_element(),
      };
      let head = TableHead::new(("heading", ix), ix + 1 + offset);
      cell(div(), ix).child(head.child(content))
    });
    let pick_all = on_select.clone().map(|on_select| {
      pick_cell().child(TableHead::new("pick-all", 1).child(selection::select_all(
        &picked,
        total,
        &self.names,
        on_select,
      )))
    });
    let rows = self.rows.into_iter().enumerate().map(|(row_ix, row)| {
      let is_picked = picked.contains(row_ix);
      let pick = on_select.clone().map(|on_select| {
        let name = row
          .first()
          .map_or_else(|| format!("row {}", row_ix + 1), |value| value.to_string());
        pick_cell().child(
          TableCell::new("pick", 1).child(selection::select_one(row_ix, &name, &picked, on_select)),
        )
      });
      let cells = row.into_iter().enumerate().map(|(ix, value)| {
        cell(div(), ix)
          .child(TableCell::new(("cell", ix), ix + 1 + offset).child(readable_once("value", value)))
      });
      TableRow::new(("row", row_ix), row_ix + 2)
        .flex()
        .border_t_1()
        .border_color(palette.border)
        .when(pick.is_some(), |this| this.aria_selected(is_picked))
        .when(is_picked, |this| this.bg(palette.selection))
        .children(pick)
        .children(cells)
    });
    let row_count = rows.len() + 1;
    div()
      .w_full()
      .overflow_hidden()
      .rounded(Radius::Large.px())
      .border_1()
      .border_color(palette.border)
      .bg(palette.surface)
      .text_size(TextSize::Base.px())
      .text_color(palette.text)
      .child(
        Table::new(self.id)
          .when_some(self.label, |this, label| this.accessibility_label(label))
          .row_count(row_count)
          .column_count(self.columns.len() + offset)
          .flex()
          .flex_col()
          // Inside the table, so its texts take the table's id and two tables keep theirs apart.
          .when(!picked.is_empty(), |this| {
            this.child(
              div()
                .px(Space::Base.px())
                .py(Space::Small200.px())
                .border_b_1()
                .border_color(palette.border)
                .bg(palette.surface_sunken)
                .child(selection::summary(picked.len(), bulk_actions, cx)),
            )
          })
          .child(
            TableHeader::new("header").child(
              TableRow::new("headings", 1)
                .flex()
                .bg(palette.surface_sunken)
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.text_secondary)
                .children(pick_all)
                .children(headings),
            ),
          )
          .child(TableBody::new("body").children(rows)),
      )
  }
}
