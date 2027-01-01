//! Menu: a list of actions that opens from a button, or at the pointer as a context menu.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
  AnyElement, App, Bounds, ElementId, FocusHandle, IntoElement, MouseButton, Pixels, Point,
  RenderOnce, Role, SharedString, Window, anchored, canvas, deferred, div, point, prelude::*, px,
};

use crate::components::button::Button;
use crate::components::popup_list::{
  Row, arrow_keys, guard, list_scroll, row_focus, separator, surface,
};
use crate::icons::IconName;
use crate::theme::{Palette, Theme};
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

/// Which entries can be picked, and the key each keeps its focus handle by.
fn entries(items: &[MenuItem]) -> (Vec<bool>, Vec<SharedString>) {
  let enabled = items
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
  (enabled, keys)
}

/// The rows of `items`; picking one calls `dismiss`, then its action.
fn action_rows(
  items: Vec<MenuItem>,
  handles: &[FocusHandle],
  dismiss: ActionHandler,
  palette: &Palette,
) -> Vec<AnyElement> {
  items
    .into_iter()
    .enumerate()
    .map(|(index, item)| match item {
      MenuItem::Separator => separator(palette),
      MenuItem::Action {
        label,
        icon,
        tone,
        shortcut,
        disabled,
        on_select,
        ..
      } => {
        let dismiss = dismiss.clone();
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
          focus: handles[index].clone(),
          on_click: Box::new(move |_, window, cx| {
            dismiss(window, cx);
            on_select(window, cx);
          }),
        }
        .render(palette)
      }
    })
    .collect()
}

impl RenderOnce for Menu {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let id = self.id.clone();
    let items = self.items;
    let (enabled, keys) = entries(&items);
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
        let dismiss: ActionHandler = Rc::new(move |window, cx| {
          popover.update(cx, |popover, cx| popover.dismiss(window, cx));
        });
        let rows = action_rows(items, &handles, dismiss, &palette);
        surface((id.clone(), "menu"), &list_focus, &scroll, cx)
          .role(Role::Menu)
          .on_key_down(arrow_keys(handles.clone(), enabled.clone(), scroll.clone()))
          .children(rows)
      });
    guard(disabled, popover)
  }
}

/// Where an open [`ContextMenu`] is, and who had focus before it.
struct ContextState {
  at: Option<Point<Pixels>>,
  before: Option<FocusHandle>,
  /// The target's bounds last frame, to open from the keyboard beside it.
  bounds: Rc<Cell<Bounds<Pixels>>>,
  /// Held while open, so a popover the menu opened from keeps open on a press in the menu.
  popup: Option<gpui_base::DeferredPopover>,
}

/// Actions for what is under the pointer, opened with a right click on `target`, or from the
/// keyboard with Shift-F10 while focus is inside it:
///
/// ```ignore
/// ContextMenu::new("file-menu", file_row).items([
///   MenuItem::action("Rename", |_, _| {}),
///   MenuItem::separator(),
///   MenuItem::action("Delete", |_, _| {}).tone(Tone::Critical),
/// ])
/// ```
///
/// The menu opens at the pointer with its first action focused. The arrow keys, Home and End
/// move between the actions; Escape or a press outside closes it, and focus goes back to where
/// it was. Put the same actions somewhere a person can find without a right click too.
#[derive(IntoElement)]
pub struct ContextMenu {
  id: ElementId,
  target: AnyElement,
  items: Vec<MenuItem>,
}

impl ContextMenu {
  pub fn new(id: impl Into<ElementId>, target: impl IntoElement) -> Self {
    Self {
      id: id.into(),
      target: target.into_any_element(),
      items: Vec::new(),
    }
  }

  pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
    self.items.extend(items);
    self
  }
}

impl RenderOnce for ContextMenu {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let id = self.id.clone();
    let (enabled, keys) = entries(&self.items);
    let scroll = list_scroll(&id, window, cx);
    let focus = row_focus(&id, keys, &enabled, &scroll, window, cx);
    let (handles, list_focus) = (focus.handles, focus.surface);
    let first = enabled.iter().position(|enabled| *enabled);
    let state = window.use_keyed_state((id.clone(), "context"), cx, |_, _| ContextState {
      at: None,
      before: None,
      bounds: Rc::default(),
      popup: None,
    });
    let (at, bounds) = {
      let state = state.read(cx);
      (state.at, state.bounds.clone())
    };

    let open = {
      let (state, handles, list_focus) = (state.clone(), handles.clone(), list_focus.clone());
      let scroll = scroll.clone();
      move |at: Point<Pixels>, window: &mut Window, cx: &mut App| {
        let before = window.focused(cx);
        state.update(cx, |state, cx| {
          // Opened again while open, it moves but still gives focus back to where it first was.
          if state.at.is_none() {
            state.before = before;
            state.popup = Some(gpui_base::GlobalState::register_deferred_popover(cx));
          }
          state.at = Some(at);
          cx.notify();
        });
        // The list keeps its scroll between openings, so it starts back at the first action.
        scroll.scroll_to_item(first.unwrap_or(0));
        match first {
          Some(first) => handles[first].focus(window, cx),
          None => list_focus.focus(window, cx),
        }
      }
    };
    let close: ActionHandler = {
      let state = state.clone();
      Rc::new(move |window, cx| {
        let before = state.update(cx, |state, cx| {
          cx.notify();
          state.at = None;
          state.popup = None;
          state.before.take()
        });
        if let Some(before) = before {
          before.focus(window, cx);
        }
      })
    };

    let menu = at.map(|at| {
      let palette = *Theme::palette(cx);
      let rows = action_rows(self.items, &handles, close.clone(), &palette);
      let (on_escape, on_outside) = (close.clone(), close.clone());
      let arrows = arrow_keys(handles.clone(), enabled.clone(), scroll.clone());
      deferred(
        anchored().position(at).snap_to_window().child(
          surface((id.clone(), "menu"), &list_focus, &scroll, cx)
            .role(Role::Menu)
            .occlude()
            // gpui-base's popover context binds Escape to Cancel here, ahead of an enclosing
            // dialog's, so Escape closes only the menu.
            .key_context("PopoverContent")
            .on_action(move |_: &gpui_base::actions::Cancel, window, cx| {
              on_escape(window, cx);
              cx.stop_propagation();
            })
            .on_key_down(arrows)
            .on_mouse_down_out(move |_, window, cx| on_outside(window, cx))
            .children(rows),
        ),
      )
      // Above the dialog the target is in, if any, and below any opened after it.
      .with_priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY))
    });

    let (by_pointer, by_keys) = (open.clone(), open);
    div()
      .id(self.id)
      .relative()
      .on_mouse_down(MouseButton::Right, move |event, window, cx| {
        by_pointer(event.position, window, cx);
        cx.stop_propagation();
      })
      .on_key_down(move |event, window, cx| {
        let keystroke = &event.keystroke;
        if keystroke.key == "f10" && keystroke.modifiers.shift {
          let bounds = bounds.get();
          by_keys(bounds.origin + point(px(8.0), px(8.0)), window, cx);
          cx.stop_propagation();
        }
      })
      .child(self.target)
      .child({
        let bounds = state.read(cx).bounds.clone();
        canvas(move |frame, _, _| bounds.set(frame), |_, _, _, _| {})
          .absolute()
          .inset_0()
      })
      .children(menu)
  }
}
