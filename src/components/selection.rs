//! What [`IndexTable`](super::IndexTable) and [`ResourceList`](super::ResourceList) share: which
//! of their items are picked, the box that picks them all, and the bar of actions on the picked
//! ones.

use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, IntoElement, SharedString, Window, div, prelude::*};

use crate::components::checkbox::Checkbox;
use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{Space, TextSize};

pub(crate) type SelectHandler = Rc<dyn Fn(&Vec<usize>, &mut Window, &mut App)>;

/// What the items are called, one and several, as in "1 order" and "3 orders".
#[derive(Debug, Clone)]
pub(crate) struct Names {
  pub(crate) one: SharedString,
  pub(crate) many: SharedString,
}

impl Names {
  pub(crate) fn new(one: &str, many: &str) -> Self {
    Self {
      one: SharedString::from(one.to_string()),
      many: SharedString::from(many.to_string()),
    }
  }

  pub(crate) fn count(&self, count: usize) -> String {
    let name = if count == 1 { &self.one } else { &self.many };
    format!("{count} {name}")
  }
}

/// The items picked, by their place in the list, and where a change goes. The app owns them:
/// [`Selection::on_select`] hears the whole new set, and the app passes it back.
#[derive(Default)]
pub(crate) struct Selection {
  selected: Vec<usize>,
  on_select: Option<SelectHandler>,
  bulk_actions: Vec<AnyElement>,
}

impl Selection {
  pub(crate) fn selected(&mut self, selected: impl IntoIterator<Item = usize>) {
    self.selected = selected.into_iter().collect();
    self.selected.sort_unstable();
    self.selected.dedup();
  }

  pub(crate) fn on_select(
    &mut self,
    on_select: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static,
  ) {
    self.on_select = Some(Rc::new(on_select));
  }

  pub(crate) fn bulk_actions(&mut self, actions: impl IntoIterator<Item = AnyElement>) {
    self.bulk_actions.extend(actions);
  }

  /// The picked items among `total`, in order, leaving out any past the end: one copy for all
  /// the rows to share. None without a listener, since nothing can be picked then.
  pub(crate) fn picked(&self, total: usize) -> Picked {
    if self.on_select.is_none() {
      return Picked(Rc::from([]));
    }
    Picked(
      self
        .selected
        .iter()
        .copied()
        .filter(|ix| *ix < total)
        .collect(),
    )
  }

  pub(crate) fn take_bulk_actions(&mut self) -> Vec<AnyElement> {
    std::mem::take(&mut self.bulk_actions)
  }

  pub(crate) fn handler(&self) -> Option<SelectHandler> {
    self.on_select.clone()
  }
}

/// The items picked, in order, shared by every row.
#[derive(Clone)]
pub(crate) struct Picked(Rc<[usize]>);

impl Picked {
  pub(crate) fn contains(&self, ix: usize) -> bool {
    self.0.binary_search(&ix).is_ok()
  }

  pub(crate) fn len(&self) -> usize {
    self.0.len()
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.0.is_empty()
  }
}

pub(crate) fn toggled(picked: &[usize], ix: usize, on: bool) -> Vec<usize> {
  let mut next: Vec<usize> = picked.iter().copied().filter(|item| *item != ix).collect();
  if on {
    next.push(ix);
    next.sort_unstable();
  }
  next
}

/// The box that picks every item: checked when all are, a dash when some are. A press with some
/// or none picked picks them all; with all picked it clears them.
pub(crate) fn select_all(
  picked: &Picked,
  total: usize,
  names: &Names,
  on_select: SelectHandler,
) -> Checkbox {
  let all = total > 0 && picked.len() == total;
  Checkbox::new("select-all")
    .accessibility_label(format!("Select all {}", names.many))
    .checked(all)
    .indeterminate(!all && !picked.is_empty())
    .disabled(total == 0)
    .on_change(move |on, window, cx| {
      let next = if *on {
        (0..total).collect()
      } else {
        Vec::new()
      };
      on_select(&next, window, cx)
    })
}

pub(crate) fn select_one(
  ix: usize,
  name: &str,
  picked: &Picked,
  on_select: SelectHandler,
) -> Checkbox {
  let picked = picked.clone();
  Checkbox::new(("select", ix))
    .accessibility_label(format!("Select {name}"))
    .checked(picked.contains(ix))
    .on_change(move |on, window, cx| on_select(&toggled(&picked.0, ix, *on), window, cx))
}

/// "3 selected" and the actions on them, in a row.
pub(crate) fn summary(count: usize, actions: Vec<AnyElement>, cx: &App) -> impl IntoElement {
  let palette = *Theme::palette(cx);
  div()
    .flex()
    .flex_wrap()
    .items_center()
    .gap(Space::Small200.px())
    .child(
      div()
        .mr(Space::Small200.px())
        .text_size(TextSize::Base.px())
        .font_weight(FontWeight::MEDIUM)
        .text_color(palette.text)
        .child(readable_once(
          "selected",
          SharedString::from(format!("{count} selected")),
        )),
    )
    .children(actions)
}

#[cfg(test)]
mod tests {
  use super::{Names, toggled};

  #[test]
  fn an_item_turns_on_and_off_in_order() {
    assert_eq!(toggled(&[0, 3], 1, true), vec![0, 1, 3]);
    assert_eq!(toggled(&[0, 1, 3], 1, false), vec![0, 3]);
    assert_eq!(toggled(&[0, 1], 1, true), vec![0, 1], "once only");
  }

  #[test]
  fn a_count_names_one_or_many() {
    let names = Names::new("order", "orders");
    assert_eq!(names.count(1), "1 order");
    assert_eq!(names.count(0), "0 orders");
    assert_eq!(names.count(3), "3 orders");
  }
}
