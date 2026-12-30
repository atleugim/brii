//! The controls answer the pointer and the keyboard as they should, in GPUI's test window.

use std::cell::RefCell;
use std::rc::Rc;

use brii::{
  Button, Checkbox, InputState, Menu, MenuItem, Select, SelectOption, Switch, TextField, Theme,
};
use gpui::{
  AppContext as _, Context, ElementId, Entity, IntoElement, Modifiers, Render, SharedString,
  TestAppContext, VisualTestContext, Window, div, prelude::*,
};

/// What the controls in a harness reported.
type Log = Rc<RefCell<Vec<String>>>;

fn setup(cx: &mut TestAppContext) {
  cx.update(|cx| brii::init(Theme::light(), cx));
}

/// Draws the window, as GPUI does before a frame is shown.
fn draw(cx: &mut VisualTestContext) {
  cx.run_until_parked();
  cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Clicks the middle of the element with `id`.
fn click(cx: &mut VisualTestContext, id: impl Into<ElementId>) {
  draw(cx);
  let id = id.into();
  let center = cx.update(|window, _| {
    gpui_base::test_support::find(window, &[], &id)
      .unwrap_or_else(|| panic!("{id:?} is on screen"))
      .bounds()
      .center()
  });
  cx.simulate_click(center, Modifiers::default());
  draw(cx);
}

/// Whether an element with `id` is drawn.
fn shown(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
  draw(cx);
  let id = id.into();
  cx.update(|window, _| {
    gpui_base::test_support::find_all(window, &[], &id)
      .iter()
      .any(|element| element.visible())
  })
}

struct Toggles {
  log: Log,
  checked: bool,
}

impl Render for Toggles {
  fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let log = self.log.clone();
    let switch_log = self.log.clone();
    div()
      .flex()
      .flex_col()
      .child(
        Checkbox::new("checkbox")
          .label("Notifications")
          .checked(self.checked)
          .on_change(cx.listener(move |this, checked: &bool, _, cx| {
            log.borrow_mut().push(format!("checkbox {checked}"));
            this.checked = *checked;
            cx.notify();
          })),
      )
      .child(
        Switch::new("switch")
          .label("Dark mode")
          .on_change(move |checked, _, _| {
            switch_log.borrow_mut().push(format!("switch {checked}"))
          }),
      )
  }
}

#[gpui::test]
fn a_checkbox_and_a_switch_report_the_value_they_should_take(cx: &mut TestAppContext) {
  setup(cx);
  let log = Log::default();
  let (_, cx) = cx.add_window_view({
    let log = log.clone();
    move |_, _| Toggles {
      log,
      checked: false,
    }
  });

  click(cx, "checkbox");
  click(cx, "checkbox");
  click(cx, "switch");

  assert_eq!(
    *log.borrow(),
    ["checkbox true", "checkbox false", "switch true"]
  );
}

struct MenuHarness {
  log: Log,
}

impl Render for MenuHarness {
  fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
    let rename = self.log.clone();
    let delete = self.log.clone();
    div()
      .size_full()
      .child(Menu::new("menu", Button::new("trigger", "File")).items([
        MenuItem::action("Rename", move |_, _| {
          rename.borrow_mut().push("rename".into())
        }),
        MenuItem::separator(),
        MenuItem::action("Delete", move |_, _| {
          delete.borrow_mut().push("delete".into())
        }),
      ]))
  }
}

#[gpui::test]
fn a_menu_opens_from_its_button_runs_the_picked_action_and_closes(cx: &mut TestAppContext) {
  setup(cx);
  let log = Log::default();
  let (_, cx) = cx.add_window_view({
    let log = log.clone();
    move |window, cx| {
      let harness = cx.new(|_| MenuHarness { log });
      gpui_base::Root::new(harness, window, cx)
    }
  });

  assert!(!shown(cx, 2usize), "the menu starts closed");
  click(cx, "trigger");
  assert!(shown(cx, 2usize), "clicking the button opens the menu");

  click(cx, 2usize);
  assert_eq!(*log.borrow(), ["delete"]);
  assert!(!shown(cx, 2usize), "picking an action closes the menu");
}

struct SelectHarness {
  value: Option<SharedString>,
}

impl Render for SelectHarness {
  fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    div().size_full().child(
      Select::new("language")
        .label("Language")
        .options([
          SelectOption::new("en", "English"),
          SelectOption::new("es", "Español"),
        ])
        .value(self.value.clone())
        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
          this.value = Some(value.clone());
          cx.notify();
        })),
    )
  }
}

#[gpui::test]
fn a_select_reports_the_picked_option(cx: &mut TestAppContext) {
  setup(cx);
  let harness = Rc::new(RefCell::new(None::<Entity<SelectHarness>>));
  let (_, cx) = cx.add_window_view({
    let harness = harness.clone();
    move |window, cx| {
      let view = cx.new(|_| SelectHarness {
        value: Some("en".into()),
      });
      *harness.borrow_mut() = Some(view.clone());
      gpui_base::Root::new(view, window, cx)
    }
  });
  let harness = harness.borrow().clone().expect("the harness is open");

  click(cx, (ElementId::from("language"), "trigger"));
  click(cx, 1usize);

  let value = cx.update(|_, cx| harness.read(cx).value.clone());
  assert_eq!(value.as_deref(), Some("es"));
  assert!(!shown(cx, 1usize), "picking an option closes the list");
}

struct FieldHarness {
  name: Entity<InputState>,
}

impl Render for FieldHarness {
  fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
    div()
      .size_full()
      .child(TextField::new(&self.name).label("Name"))
  }
}

#[gpui::test]
fn a_text_field_takes_what_is_typed_after_a_click(cx: &mut TestAppContext) {
  setup(cx);
  let name = Rc::new(RefCell::new(None::<Entity<InputState>>));
  let (_, cx) = cx.add_window_view({
    let name = name.clone();
    move |window, cx| {
      let state = cx.new(|cx| InputState::new(window, cx));
      *name.borrow_mut() = Some(state.clone());
      let harness = cx.new(|_| FieldHarness { name: state });
      gpui_base::Root::new(harness, window, cx)
    }
  });
  let name = name.borrow().clone().expect("the field is open");

  // The harness puts the field at the window's top left: its 18px label, a 4px gap, then the
  // 32px frame. The frame hands its own semantics to the editor, so it is clicked by position.
  draw(cx);
  cx.simulate_click(
    gpui::point(gpui::px(40.0), gpui::px(38.0)),
    Modifiers::default(),
  );
  draw(cx);
  cx.simulate_input("Ada");
  draw(cx);

  let value = cx.update(|_, cx| name.read(cx).value());
  assert_eq!(value.as_ref(), "Ada");
}
