//! IndexTable: a table of an app's records, such as orders or products, where the person picks
//! rows and acts on them together.

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};

use crate::components::data_table::{DataColumn, DataTable, SortDirection};
use crate::components::selection::Names;

/// A [`DataTable`] whose rows can be picked. A box at the start of each row picks it, and one in
/// the headings picks them all, showing a dash when only some are. While any are picked, a bar
/// over the table says how many and holds [`IndexTable::bulk_actions`].
///
/// The app owns which rows are picked, by their place in the rows given: render the set
/// [`IndexTable::on_select`] reports back through [`IndexTable::selected`]. Each row's box is
/// named for its first value, as in "Select #1001".
///
/// ```ignore
/// IndexTable::new("orders")
///   .resource_name("order", "orders")
///   .columns([DataColumn::new("Order"), DataColumn::new("Total").numeric()])
///   .rows([["#1001", "$42.00"], ["#1002", "$18.50"]])
///   .selected(self.picked.clone())
///   .on_select(cx.listener(|this, picked: &Vec<usize>, _, cx| {
///     this.picked = picked.clone();
///     cx.notify();
///   }))
///   .bulk_actions([Button::new("archive", "Archive").into_any_element()])
/// ```
#[derive(IntoElement)]
pub struct IndexTable {
  table: DataTable,
}

impl IndexTable {
  pub fn new(id: impl Into<ElementId>) -> Self {
    Self {
      table: DataTable::new(id),
    }
  }

  /// What the table lists, for assistive technology.
  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.table = self.table.label(label);
    self
  }

  /// What one row and several are, as in "Select all orders". Rows and row by default.
  pub fn resource_name(mut self, one: &str, many: &str) -> Self {
    self.table.names = Names::new(one, many);
    self
  }

  pub fn columns(mut self, columns: impl IntoIterator<Item = DataColumn>) -> Self {
    self.table = self.table.columns(columns);
    self
  }

  /// The rows, a value per column.
  pub fn rows<R, V>(mut self, rows: impl IntoIterator<Item = R>) -> Self
  where
    R: IntoIterator<Item = V>,
    V: Into<SharedString>,
  {
    self.table = self.table.rows(rows);
    self
  }

  /// The column the rows are sorted by, and which way.
  pub fn sort(mut self, column: usize, direction: SortDirection) -> Self {
    self.table = self.table.sort(column, direction);
    self
  }

  /// Called with the column and direction a sortable heading asks for.
  pub fn on_sort(
    mut self,
    on_sort: impl Fn(&(usize, SortDirection), &mut Window, &mut App) + 'static,
  ) -> Self {
    self.table = self.table.on_sort(on_sort);
    self
  }

  /// The rows picked, by their place in the rows given.
  pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
    self.table.selection.selected(selected);
    self
  }

  /// Called with the whole set of rows picked after a press. Without it rows cannot be picked.
  pub fn on_select(
    mut self,
    on_select: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.table.selection.on_select(on_select);
    self
  }

  /// Buttons that act on the picked rows, shown while any are picked.
  pub fn bulk_actions(mut self, actions: impl IntoIterator<Item = gpui::AnyElement>) -> Self {
    self.table.selection.bulk_actions(actions);
    self
  }
}

impl RenderOnce for IndexTable {
  fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    self.table
  }
}
