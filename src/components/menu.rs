//! Menu: a list of actions that opens from a button.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, Role, SharedString, Window, div, prelude::*};

use crate::components::button::Button;
use crate::components::popup_list::{
  Row, arrow_keys, guard, list_scroll, row_focus, separator, surface,
};
use crate::icons::IconName;
use crate::theme::Theme;
use crate::tokens::{TextSize, Tone};

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// One entry of a [`Menu`].
pub enum MenuItem {
  Action {
    id: Option<SharedString>,
    label: SharedString,
    icon: Option<IconName>,
    tone: Tone,
    shortcut: Option<SharedString>,
    disabled: bool,
    on_select: ActionHandler,
  },
  Separator,
}

impl MenuItem {
  /// An action that runs `on_select` and closes the menu.
  pub fn action(
    label: impl Into<SharedString>,
    on_select: impl Fn(&mut Window, &mut App) + 'static,
  ) -> Self {
    Self::Action {
      id: None,
      label: label.into(),
      icon: None,
      tone: Tone::Neutral,
      shortcut: None,
      disabled: false,
      on_select: Rc::new(on_select),
    }
  }

  /// What tells this action apart from the others while the menu is open, so focus stays on it
  /// when actions before it come and go. Without one an action is known by its label: give one
  /// to actions that share a label.
  pub fn id(mut self, value: impl Into<SharedString>) -> Self {
    if let Self::Action { id, .. } = &mut self {
      *id = Some(value.into());
    }
    self
  }

  /// A line between two groups of actions.
  pub fn separator() -> Self {
    Self::Separator
  }

  pub fn icon(mut self, name: IconName) -> Self {
    if let Self::Action { icon, .. } = &mut self {
      *icon = Some(name);
    }
    self
  }

  /// [`Tone::Critical`] for an action that destroys something.
  pub fn tone(mut self, value: Tone) -> Self {
    if let Self::Action { tone, .. } = &mut self {
      *tone = value;
    }
    self
  }

  /// The shortcut that does the same, shown at the end of the row, such as `"⌘D"`.
  pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
    if let Self::Action { shortcut, .. } = &mut self {
      *shortcut = Some(keys.into());
    }
    self
  }

  pub fn disabled(mut self, value: bool) -> Self {
    if let Self::Action { disabled, .. } = &mut self {
      *disabled = value;
    }
    self
  }
}

/// A [`Button`] that opens a list of actions under it, with focus on the first one. Up, Down,
/// Home and End move between the actions; Escape or a click outside closes it, and focus goes
/// back to the button.
///
/// ```ignore
/// Menu::new("file", Button::new("file-button", "File")).items([
///   MenuItem::action("Rename", |_, _| {}),
///   MenuItem::separator(),
///   MenuItem::action("Delete", |_, _| {}).tone(Tone::Critical),
/// ])
/// ```
#[derive(IntoElement)]
pub struct Menu {
  id: ElementId,
  trigger: Button,
  items: Vec<MenuItem>,
}

impl Menu {
  pub fn new(id: impl Into<ElementId>, trigger: Button) -> Self {
    Self {
      id: id.into(),
      trigger,
      items: Vec::new(),
    }
  }

  pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
    self.items.extend(items);
    self
  }
}

impl RenderOnce for Menu {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let id = self.id.clone();
    let items = self.items;
    let enabled: Vec<bool> = items
      .iter()
      .map(|item| {
        matches!(
          item,
          MenuItem::Action {
            disabled: false,
            ..
          }
        )
      })
      .collect();
    let keys = items
      .iter()
      .map(|item| match item {
        MenuItem::Action { id: Some(id), .. } => format!("id {id}").into(),
        MenuItem::Action { label, .. } => format!("label {label}").into(),
        MenuItem::Separator => SharedString::default(),
      })
      .collect();
    let scroll = list_scroll(&id, window, cx);
    let rows = row_focus(&id, keys, &enabled, &scroll, window, cx);
    let (handles, list_focus) = (rows.handles, rows.surface);
    let first = enabled.iter().position(|enabled| *enabled);
    let disabled = self.trigger.is_disabled();
    let popover = gpui_base::Popover::new(self.id)
      .trigger(self.trigger.opens_popup())
      .when(disabled, |this| this.open(false))
      .when_some(first, |this, first| this.track_focus(&handles[first]))
      .on_open_change({
        let scroll = scroll.clone();
        move |open, _, _| {
          if *open {
            scroll.scroll_to_item(first.unwrap_or(0));
          }
        }
      })
      .content(move |_, _, cx| {
        let palette = *Theme::palette(cx);
        let popover = cx.entity();
        let rows = items
          .into_iter()
          .enumerate()
          .map(|(index, item)| match item {
            MenuItem::Separator => separator(&palette),
            MenuItem::Action {
              label,
              icon,
              tone,
              shortcut,
              disabled,
              on_select,
              ..
            } => {
              let popover = popover.clone();
              let focus = handles[index].clone();
              let color = (tone != Tone::Neutral).then(|| palette.tone(tone).text);
              Row {
                id: ElementId::from(index),
                role: Role::MenuItem,
                label,
                icon,
                color,
                trailing: shortcut.map(|keys| {
                  div()
                    .text_size(TextSize::Small.px())
                    .text_color(palette.text_secondary)
                    .child(keys)
                    .into_any_element()
                }),
                selected: false,
                disabled,
                focus,
                on_click: Box::new(move |_, window, cx| {
                  popover.update(cx, |popover, cx| popover.dismiss(window, cx));
                  on_select(window, cx);
                }),
              }
              .render(&palette)
            }
          });
        surface((id.clone(), "menu"), &list_focus, &scroll, cx)
          .role(Role::Menu)
          .on_key_down(arrow_keys(handles.clone(), enabled.clone(), scroll.clone()))
          .children(rows)
      });
    guard(disabled, popover)
  }
}
