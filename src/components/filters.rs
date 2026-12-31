//! Filters: a search field over a list or table, the app's own filter controls beside it, and
//! the filters in use as tags the person can take away.

use std::rc::Rc;

use gpui::{
  AnyElement, App, ElementId, Entity, IntoElement, RenderOnce, SharedString, Window, div,
  prelude::*,
};
use gpui_base::input::InputState;

use crate::components::button::{Button, ButtonVariant};
use crate::components::tag::Tag;
use crate::components::text_field::TextField;
use crate::icons::IconName;
use crate::tokens::{ControlSize, Space};

type RemoveHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ClearHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A filter in use, shown as a tag under the search field.
#[derive(Debug, Clone)]
pub struct AppliedFilter {
  key: SharedString,
  label: SharedString,
}

impl AppliedFilter {
  /// `key` names the filter to the app, as in [`Filters::on_remove`]; `label` says what it keeps,
  /// as in "Status: Paid".
  pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    Self {
      key: key.into(),
      label: label.into(),
    }
  }
}

/// A search field with the app's filter controls beside it, such as a
/// [`Popover`](super::Popover) of choices per filter, and a row of the filters in use under it.
///
/// The app owns the query, in an [`InputState`] whose placeholder also names the field to
/// assistive technology, and the filters, which it passes back through [`Filters::applied`].
/// Each filter's tag has a button that calls [`Filters::on_remove`] with its key, and
/// [`Filters::on_clear_all`] adds a button that takes them all away.
///
/// ```ignore
/// let query = cx.new(|cx| InputState::new(window, cx).placeholder("Search customers"));
/// // In render:
/// Filters::new("customer-filters", &query)
///   .child(Popover::new("status", Button::new("status", "Status")).child(status_choices))
///   .applied(self.status.map(|status| AppliedFilter::new("status", format!("Status: {status}"))))
///   .on_remove(cx.listener(|this, key: &SharedString, _, cx| this.remove(key, cx)))
///   .on_clear_all(cx.listener(|this, _, cx| this.clear(cx)))
/// ```
#[derive(IntoElement)]
pub struct Filters {
  id: ElementId,
  query: Entity<InputState>,
  controls: Vec<AnyElement>,
  applied: Vec<AppliedFilter>,
  on_remove: Option<RemoveHandler>,
  on_clear_all: Option<ClearHandler>,
  disabled: bool,
}

impl Filters {
  pub fn new(id: impl Into<ElementId>, query: &Entity<InputState>) -> Self {
    Self {
      id: id.into(),
      query: query.clone(),
      controls: Vec::new(),
      applied: Vec::new(),
      on_remove: None,
      on_clear_all: None,
      disabled: false,
    }
  }

  /// The filters in use, in the order their tags show.
  pub fn applied(mut self, applied: impl IntoIterator<Item = AppliedFilter>) -> Self {
    self.applied.extend(applied);
    self
  }

  /// Called with a filter's key when its tag's remove button is pressed.
  pub fn on_remove(
    mut self,
    on_remove: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_remove = Some(Rc::new(on_remove));
    self
  }

  /// Adds a "Clear all" button after the tags, which calls this.
  pub fn on_clear_all(mut self, on_clear_all: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    self.on_clear_all = Some(Rc::new(on_clear_all));
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

impl gpui::ParentElement for Filters {
  fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
    self.controls.extend(elements);
  }
}

impl RenderOnce for Filters {
  fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let disabled = self.disabled;
    let tags = self.applied.into_iter().enumerate().map(|(ix, filter)| {
      let key = filter.key;
      Tag::new(("filter", ix), filter.label)
        .disabled(disabled)
        .when_some(self.on_remove.clone(), |this, on_remove| {
          this.on_remove(move |window, cx| on_remove(&key, window, cx))
        })
    });
    let tags: Vec<_> = tags.collect();
    let clear = (!tags.is_empty())
      .then_some(self.on_clear_all)
      .flatten()
      .map(|on_clear_all| {
        Button::new("clear-all", "Clear all")
          .variant(ButtonVariant::Tertiary)
          .size(ControlSize::Small)
          .disabled(disabled)
          .on_click(move |_, window, cx| on_clear_all(window, cx))
      });
    let applied = (!tags.is_empty()).then(|| {
      div()
        .id("applied")
        .flex()
        .flex_wrap()
        .items_center()
        .gap(Space::Small400.px())
        .children(tags)
        .children(clear)
    });

    div()
      .id(self.id)
      .flex()
      .flex_col()
      .gap(Space::Small200.px())
      .child(
        div()
          .flex()
          .items_center()
          .gap(Space::Small200.px())
          .child(
            div().flex_1().min_w_0().child(
              TextField::new(&self.query)
                .prefix(IconName::Search)
                .disabled(disabled),
            ),
          )
          .children(self.controls),
      )
      .children(applied)
  }
}
