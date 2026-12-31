//! The controls answer the pointer and the keyboard as they should, and tell assistive technology
//! what they are, in GPUI's test window.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use brii::{
  Button, Checkbox, InputState, Link, Menu, MenuItem, Select, SelectOption, Slider, SliderState,
  Switch, TextField, Theme, Tooltip,
};
use gpui::{
  AnyElement, AppContext as _, Context, ElementId, Entity, IntoElement, Modifiers, Render, Role,
  TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};
use gpui_base::test_support::{ElementSnapshot, find, find_all, snapshots};

/// What the controls in a harness reported.
type Log = Rc<RefCell<Vec<String>>>;

type Build = Box<dyn Fn(&Log, &mut Window, &mut Context<Harness>) -> AnyElement>;

/// A window that draws whatever `build` returns, with a log its controls write to.
struct Harness {
  log: Log,
  build: Build,
}

impl Render for Harness {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    div().size_full().child((self.build)(&self.log, window, cx))
  }
}

/// Opens a window on gpui-base's root, as an app does, drawing `build`.
fn open(
  cx: &mut TestAppContext,
  build: impl Fn(&Log, &mut Window, &mut Context<Harness>) -> AnyElement + 'static,
) -> (&mut VisualTestContext, Log, Entity<Harness>) {
  cx.update(|cx| brii::init(Theme::light(), cx));
  let log = Log::default();
  let harness = Rc::new(RefCell::new(None));
  let (_, cx) = cx.add_window_view({
    let log = log.clone();
    let harness = harness.clone();
    move |window, cx| {
      let view = cx.new(|_| Harness {
        log,
        build: Box::new(build),
      });
      *harness.borrow_mut() = Some(view.clone());
      gpui_base::Root::new(view, window, cx)
    }
  });
  let harness = harness.borrow().clone().expect("the harness is open");
  draw(cx);
  (cx, log, harness)
}

fn note(log: &Log, entry: impl Into<String>) {
  log.borrow_mut().push(entry.into());
}

/// Draws the window, as GPUI does before a frame is shown.
fn draw(cx: &mut VisualTestContext) {
  cx.run_until_parked();
  cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The element with `id`, which must be the only one.
fn element(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> ElementSnapshot {
  draw(cx);
  let id = id.into();
  cx.update(|window, _| find(window, &[], &id).unwrap_or_else(|| panic!("{id:?} is drawn")))
}

/// The element assistive technology knows by `role` and `label`.
fn by_role(cx: &mut VisualTestContext, role: Role, label: &str) -> Option<ElementSnapshot> {
  draw(cx);
  cx.update(|window, _| {
    snapshots(window)
      .into_iter()
      .find(|element| element.role() == Some(role) && element.label() == Some(label))
  })
}

fn click_at(cx: &mut VisualTestContext, element: &ElementSnapshot) {
  cx.simulate_click(element.bounds().center(), Modifiers::default());
  draw(cx);
}

fn click(cx: &mut VisualTestContext, id: impl Into<ElementId>) {
  let element = element(cx, id);
  click_at(cx, &element);
}

fn keys(cx: &mut VisualTestContext, keystrokes: &str) {
  cx.simulate_keystrokes(keystrokes);
  draw(cx);
}

fn shown(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
  draw(cx);
  let id = id.into();
  cx.update(|window, _| {
    find_all(window, &[], &id)
      .iter()
      .any(|element| element.visible())
  })
}

fn logged(log: &Log) -> Vec<String> {
  log.borrow().clone()
}

#[gpui::test]
fn a_checkbox_and_a_switch_report_the_value_they_should_take(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (checkbox, switch) = (log.clone(), log.clone());
    div()
      .flex()
      .flex_col()
      .child(
        Checkbox::new("checkbox")
          .label("Notifications")
          .on_change(move |checked, _, _| note(&checkbox, format!("checkbox {checked}"))),
      )
      .child(
        Switch::new("switch")
          .label("Dark mode")
          .checked(true)
          .on_change(move |checked, _, _| note(&switch, format!("switch {checked}"))),
      )
      .into_any_element()
  });

  click(cx, "checkbox");
  click(cx, "switch");

  assert_eq!(logged(&log), ["checkbox true", "switch false"]);
}

#[gpui::test]
fn an_indeterminate_checkbox_shows_mixed_whatever_the_builder_order(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    div()
      .flex()
      .flex_col()
      .child(
        Checkbox::new("dash-first")
          .label("Dash first")
          .indeterminate(true)
          .checked(false)
          .on_change(move |checked, _, _| note(&log, format!("{checked}"))),
      )
      .child(
        Checkbox::new("dash-last")
          .label("Dash last")
          .checked(true)
          .indeterminate(true),
      )
      .into_any_element()
  });

  for id in ["dash-first", "dash-last"] {
    let checkbox = element(cx, id);
    assert_eq!(checkbox.indeterminate(), Some(true), "{id} is mixed");
    assert_eq!(checkbox.checked(), Some(false), "{id} is not checked");
  }

  click(cx, "dash-first");
  assert_eq!(logged(&log), ["true"], "clicking a mixed box turns it on");
}

#[gpui::test]
fn disabled_controls_ignore_the_pointer(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (checkbox, switch, link, option) = (log.clone(), log.clone(), log.clone(), log.clone());
    div()
      .flex()
      .flex_col()
      .child(
        Checkbox::new("checkbox")
          .label("Off")
          .disabled(true)
          .on_change(move |_, _, _| note(&checkbox, "checkbox")),
      )
      .child(
        Switch::new("switch")
          .label("Off")
          .disabled(true)
          .on_change(move |_, _, _| note(&switch, "switch")),
      )
      .child(
        Link::new("link", "Off link")
          .disabled(true)
          .on_click(move |_, _, _| note(&link, "link")),
      )
      .child(
        Menu::new("menu", Button::new("menu-trigger", "File").disabled(true))
          .items([MenuItem::action("Rename", |_, _| {})]),
      )
      .child(
        Select::new("select")
          .disabled(true)
          .options([SelectOption::new("a", "A")])
          .on_change(move |_, _, _| note(&option, "select")),
      )
      .into_any_element()
  });

  click(cx, "checkbox");
  click(cx, "switch");
  click(cx, "link");
  click(cx, "menu-trigger");
  assert!(!shown(cx, 0usize), "the menu did not open");
  click(cx, (ElementId::from("select"), "trigger"));

  assert!(logged(&log).is_empty(), "nothing ran: {:?}", logged(&log));
  assert!(!shown(cx, 0usize), "the select did not open");
}

#[gpui::test]
fn a_menu_opens_from_its_button_runs_the_picked_action_and_closes(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (rename, delete) = (log.clone(), log.clone());
    Menu::new("menu", Button::new("trigger", "File"))
      .items([
        MenuItem::action("Rename", move |_, _| note(&rename, "rename")),
        MenuItem::separator(),
        MenuItem::action("Delete", move |_, _| note(&delete, "delete")),
      ])
      .into_any_element()
  });

  assert!(!shown(cx, 2usize), "the menu starts closed");
  click(cx, "trigger");
  assert!(shown(cx, 2usize), "clicking the button opens the menu");
  assert!(
    by_role(cx, Role::MenuItem, "Delete").is_some(),
    "its actions are menu items"
  );

  click(cx, 2usize);
  assert_eq!(logged(&log), ["delete"]);
  assert!(!shown(cx, 2usize), "picking an action closes the menu");
}

#[gpui::test]
fn a_menu_opens_from_the_keyboard_and_escape_gives_focus_back(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    Menu::new("menu", Button::new("trigger", "File"))
      .items([MenuItem::action("Rename", |_, _| {})])
      .into_any_element()
  });

  keys(cx, "tab");
  assert_eq!(
    element(cx, "trigger").focused(),
    Some(true),
    "Tab reaches the button"
  );
  keys(cx, "enter");
  assert!(shown(cx, 0usize), "Enter opens the menu");
  keys(cx, "escape");
  assert!(!shown(cx, 0usize), "Escape closes it");
  assert_eq!(
    element(cx, "trigger").focused(),
    Some(true),
    "focus goes back to the button"
  );
}

#[gpui::test]
fn a_select_reports_the_picked_option(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    Select::new("language")
      .label("Language")
      .options([
        SelectOption::new("en", "English"),
        SelectOption::new("es", "Español"),
      ])
      .value(Some("en"))
      .on_change(move |value, _, _| note(&log, value.to_string()))
      .into_any_element()
  });

  let trigger = by_role(cx, Role::ComboBox, "Language").expect("the field is a labelled combo box");
  click_at(cx, &trigger);
  let picked = element(cx, 0usize);
  assert_eq!(
    picked.selected(),
    Some(true),
    "the current option is marked selected"
  );

  click(cx, 1usize);
  assert_eq!(logged(&log), ["es"]);
  assert!(!shown(cx, 1usize), "picking an option closes the list");
}

#[gpui::test]
fn a_select_opens_from_the_keyboard_and_escape_closes_it(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    Select::new("language")
      .label("Language")
      .options([SelectOption::new("en", "English")])
      .into_any_element()
  });

  keys(cx, "tab");
  keys(cx, "enter");
  assert!(shown(cx, 0usize), "Enter opens the list");
  keys(cx, "escape");
  assert!(!shown(cx, 0usize), "Escape closes it");
  let trigger = element(cx, (ElementId::from("language"), "trigger"));
  assert_eq!(
    trigger.focused(),
    Some(true),
    "focus goes back to the field"
  );
}

#[derive(Clone)]
struct Fields {
  name: Entity<InputState>,
  password: Entity<InputState>,
}

/// A window with a name field and a masked password field.
fn open_fields(cx: &mut TestAppContext) -> (&mut VisualTestContext, Fields) {
  let fields = Rc::new(RefCell::new(None::<Fields>));
  let (cx, _, _) = open(cx, {
    let fields = fields.clone();
    move |_, window, cx| {
      let mut fields = fields.borrow_mut();
      let fields = fields.get_or_insert_with(|| Fields {
        name: cx.new(|cx| InputState::new(window, cx).placeholder("Ada Lovelace")),
        password: cx.new(|cx| {
          InputState::new(window, cx)
            .masked(true)
            .default_value("hunter2")
        }),
      });
      div()
        .flex()
        .flex_col()
        .child(TextField::new(&fields.name).label("Name"))
        .child(TextField::new(&fields.password).label("Password"))
        .into_any_element()
    }
  });
  let fields = fields.borrow().clone().expect("the fields are drawn");
  (cx, fields)
}

#[gpui::test]
fn a_text_field_is_a_labelled_text_input_that_takes_what_is_typed(cx: &mut TestAppContext) {
  let (cx, fields) = open_fields(cx);

  let name = by_role(cx, Role::TextInput, "Name").expect("the field is a labelled text input");
  assert_eq!(name.placeholder(), Some("Ada Lovelace"));
  click_at(cx, &name);
  cx.simulate_input("Ada");
  draw(cx);

  assert_eq!(
    cx.update(|_, cx| fields.name.read(cx).value()).as_ref(),
    "Ada"
  );
  let name = by_role(cx, Role::TextInput, "Name").expect("the field is still there");
  assert_eq!(
    name.value(),
    Some("Ada"),
    "assistive technology reads the value"
  );
}

#[gpui::test]
fn a_masked_text_field_keeps_its_value_from_assistive_technology(cx: &mut TestAppContext) {
  let (cx, _) = open_fields(cx);

  let password = by_role(cx, Role::TextInput, "Password").expect("the field is a text input");
  assert_ne!(password.value(), Some("hunter2"));
}

#[gpui::test]
fn a_slider_moves_with_the_pointer_and_the_arrow_keys(cx: &mut TestAppContext) {
  let volume = Rc::new(RefCell::new(None::<Entity<SliderState>>));
  let (cx, _, _) = open(cx, {
    let volume = volume.clone();
    move |_, _, cx| {
      let state = volume
        .borrow_mut()
        .get_or_insert_with(|| {
          cx.new(|_| {
            SliderState::new()
              .min(0.0)
              .max(100.0)
              .step(1.0)
              .default_value(40.0)
          })
        })
        .clone();
      div()
        .w(px(200.0))
        .child(Slider::new(&state).label("Volume"))
        .into_any_element()
    }
  });
  let volume = volume.borrow().clone().expect("the slider is drawn");
  let value = |cx: &mut VisualTestContext| cx.update(|_, cx| volume.read(cx).value().end());

  // Its label is 18px tall and the track sits under it, 4px down, 20px tall.
  cx.simulate_click(point(px(190.0), px(32.0)), Modifiers::default());
  draw(cx);
  let after_click = value(cx);
  assert!(
    after_click > 90.0,
    "a click near the end moves it there: {after_click}"
  );

  keys(cx, "left");
  assert_eq!(
    value(cx),
    after_click - 1.0,
    "the left arrow takes a step down"
  );
}

#[gpui::test]
fn a_link_runs_its_action(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    Link::new("link", "Settings")
      .on_click(move |_, _, _| note(&log, "link"))
      .into_any_element()
  });

  click(cx, "link");
  assert_eq!(logged(&log), ["link"]);
}

#[gpui::test]
fn a_button_shows_its_tooltip_while_the_pointer_rests_on_it(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    Button::new("save", "Save")
      .tooltip(Tooltip::text("Save the file").shortcut(["⌘", "S"]))
      .into_any_element()
  });

  let save = element(cx, "save");
  cx.simulate_mouse_move(save.bounds().center(), None, Modifiers::default());
  cx.executor().advance_clock(Duration::from_secs(2));
  draw(cx);

  assert!(shown(cx, "brii-tooltip"), "the tooltip shows");
  // Its text and shortcut reach assistive technology without clashing.
  cx.simulate_accessibility_activation();
  draw(cx);
}

#[gpui::test]
fn the_controls_are_labelled_for_assistive_technology(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .flex()
      .flex_col()
      .child(Checkbox::new("checkbox").label("Notifications"))
      .child(Switch::new("switch").label("Dark mode"))
      .child(Button::new("button", "Save"))
      .into_any_element()
  });

  assert!(by_role(cx, Role::CheckBox, "Notifications").is_some());
  assert!(by_role(cx, Role::Switch, "Dark mode").is_some());
}

/// Presses and lets go of `key`, as a real keyboard does: a focused button clicks on the way up.
fn press(cx: &mut VisualTestContext, key: &str) {
  let keystroke =
    cx.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).expect("a key"));
  cx.simulate_event(gpui::KeyDownEvent {
    keystroke: keystroke.clone(),
    is_held: false,
    prefer_character_input: false,
  });
  cx.simulate_event(gpui::KeyUpEvent { keystroke });
  draw(cx);
}

/// Whether the row at `index` of the open list has focus.
fn row_focused(cx: &mut VisualTestContext, index: usize) -> bool {
  element(cx, index).focused() == Some(true)
}

#[gpui::test]
fn the_arrow_keys_move_through_a_menu_skipping_what_cannot_be_picked(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (rename, delete) = (log.clone(), log.clone());
    Menu::new("menu", Button::new("trigger", "File"))
      .items([
        MenuItem::action("Rename", move |_, _| note(&rename, "rename")),
        MenuItem::separator(),
        MenuItem::action("Archive", |_, _| {}).disabled(true),
        MenuItem::action("Delete", move |_, _| note(&delete, "delete")),
      ])
      .into_any_element()
  });

  keys(cx, "tab enter");
  assert!(row_focused(cx, 0), "the menu opens on its first action");
  keys(cx, "down");
  assert!(
    row_focused(cx, 3),
    "Down skips the separator and the disabled action"
  );
  keys(cx, "down");
  assert!(row_focused(cx, 0), "Down wraps to the top");
  keys(cx, "up");
  assert!(row_focused(cx, 3), "Up wraps to the bottom");
  keys(cx, "home");
  assert!(row_focused(cx, 0), "Home goes to the first action");
  keys(cx, "end");
  press(cx, "enter");

  assert_eq!(logged(&log), ["delete"], "Enter runs the focused action");
  assert!(!shown(cx, 0usize), "and closes the menu");
}

#[gpui::test]
fn a_select_opens_on_the_picked_option_and_the_arrow_keys_move_through_it(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    Select::new("language")
      .label("Language")
      .options([
        SelectOption::new("en", "English"),
        SelectOption::new("es", "Español"),
        SelectOption::new("fr", "Français"),
      ])
      .value(Some("es"))
      .on_change(move |value, _, _| note(&log, value.to_string()))
      .into_any_element()
  });

  keys(cx, "tab enter");
  assert!(row_focused(cx, 1), "the list opens on the picked option");
  keys(cx, "down");
  assert!(row_focused(cx, 2));
  keys(cx, "down");
  assert!(row_focused(cx, 0), "Down wraps to the top");
  keys(cx, "end");
  assert!(row_focused(cx, 2), "End goes to the last option");
  press(cx, "enter");

  assert_eq!(logged(&log), ["fr"], "Enter picks the focused option");
  assert!(!shown(cx, 0usize), "and closes the list");
}

#[gpui::test]
fn setting_the_theme_before_init_still_binds_the_keys(cx: &mut TestAppContext) {
  cx.update(|cx| brii::set_theme(Theme::dark(), cx));
  let (cx, _, _) = open(cx, |_, _, _| {
    Menu::new("menu", Button::new("trigger", "File"))
      .items([MenuItem::action("Rename", |_, _| {})])
      .into_any_element()
  });

  keys(cx, "tab enter");
  assert!(shown(cx, 0usize), "Enter opens the menu");
  keys(cx, "escape");
  assert!(!shown(cx, 0usize), "Escape closes it");
}

#[gpui::test]
fn a_menu_with_nothing_to_pick_still_closes_and_gives_focus_back(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    Menu::new("menu", Button::new("trigger", "File"))
      .items([
        MenuItem::action("Rename", |_, _| {}).disabled(true),
        MenuItem::separator(),
        MenuItem::action("Delete", |_, _| {}).disabled(true),
      ])
      .into_any_element()
  });

  keys(cx, "tab enter");
  assert!(shown(cx, 0usize), "Enter opens the menu");
  keys(cx, "down");
  assert!(
    !row_focused(cx, 0) && !row_focused(cx, 2),
    "no disabled action takes focus"
  );
  keys(cx, "escape");
  assert!(!shown(cx, 0usize), "Escape closes it");
  assert_eq!(
    element(cx, "trigger").focused(),
    Some(true),
    "focus goes back to the button"
  );
}

#[gpui::test]
fn a_button_is_named_by_its_label_unless_told_otherwise(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .flex()
      .child(Button::new("save", "Save"))
      .child(Button::new("more", "…").accessibility_label("More actions"))
      .into_any_element()
  });

  assert!(by_role(cx, Role::Button, "Save").is_some());
  assert!(by_role(cx, Role::Button, "More actions").is_some());
}

/// A row an app builds in a helper, so every text in it is made at the same place.
fn price_row(price: &'static str) -> impl IntoElement {
  div()
    .flex()
    .child(brii::text(price))
    .child(brii::badge("Active"))
    .child(brii::kbd(["⌘", "K"]))
    .child(brii::paragraph(price))
    .child(brii::heading(price))
}

#[gpui::test]
fn equal_texts_from_one_helper_all_reach_assistive_technology(cx: &mut TestAppContext) {
  let (cx, _, harness) = open(cx, |_, _, _| {
    div()
      .flex()
      .flex_col()
      .children(["$0", "$0", "$0"].map(price_row))
      .into_any_element()
  });
  cx.simulate_accessibility_activation();
  draw(cx);
  // Drawn again, as after any change: each text keeps its own node.
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
}

#[gpui::test]
fn a_select_tells_assistive_technology_what_is_picked(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .flex()
      .flex_col()
      .child(
        Select::new("language")
          .label("Language")
          .options([SelectOption::new("en", "English")])
          .value(Some("en")),
      )
      .child(
        Select::new("theme")
          .placeholder("Choose a theme")
          .options([SelectOption::new("dark", "Dark")]),
      )
      .into_any_element()
  });

  let language = by_role(cx, Role::ComboBox, "Language").expect("the labelled select");
  assert_eq!(
    language.value(),
    Some("English"),
    "the picked option is its value"
  );
  let theme = by_role(cx, Role::ComboBox, "Choose a theme")
    .expect("without a label, the placeholder names the select");
  assert_eq!(theme.value(), Some("Choose a theme"));
}

#[gpui::test]
fn a_link_with_an_action_runs_it_instead_of_opening_its_url(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    Link::new("link", "Docs")
      .href("https://example.com")
      .on_click(move |_, _, _| note(&log, "link"))
      .into_any_element()
  });

  click(cx, "link");
  assert_eq!(logged(&log), ["link"]);
  assert_eq!(cx.opened_url(), None, "the browser stays closed");
}

#[gpui::test]
fn a_menu_or_select_disabled_while_focused_ignores_the_keyboard(cx: &mut TestAppContext) {
  let disabled = Rc::new(Cell::new(false));
  let (cx, _, harness) = open(cx, {
    let disabled = disabled.clone();
    move |_, _, _| {
      div()
        .flex()
        .flex_col()
        .child(
          Menu::new(
            "menu",
            Button::new("menu-trigger", "File").disabled(disabled.get()),
          )
          .items([MenuItem::action("Rename", |_, _| {})]),
        )
        .child(
          Select::new("select")
            .disabled(disabled.get())
            .options([SelectOption::new("a", "A")]),
        )
        .into_any_element()
    }
  });

  for (tabs, trigger) in [
    ("tab", ElementId::from("menu-trigger")),
    ("tab tab", (ElementId::from("select"), "trigger").into()),
  ] {
    disabled.set(false);
    cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
    keys(cx, tabs);
    assert_eq!(
      element(cx, trigger.clone()).focused(),
      Some(true),
      "{trigger:?} has focus"
    );
    disabled.set(true);
    cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
    draw(cx);
    press(cx, "enter");
    assert!(!shown(cx, 0usize), "Enter left {trigger:?} closed");
    press(cx, "space");
    assert!(!shown(cx, 0usize), "Space left {trigger:?} closed");
    cx.update(|window, cx| window.blur(cx));
  }
}

#[gpui::test]
fn the_arrow_keys_still_work_when_options_are_added_to_an_open_select(cx: &mut TestAppContext) {
  let options = Rc::new(RefCell::new(vec![("a", "A"), ("b", "B")]));
  let (cx, _, harness) = open(cx, {
    let options = options.clone();
    move |_, _, _| {
      Select::new("select")
        .options(
          options
            .borrow()
            .iter()
            .map(|(value, label)| SelectOption::new(*value, *label)),
        )
        .into_any_element()
    }
  });

  keys(cx, "tab enter");
  keys(cx, "down");
  assert!(row_focused(cx, 1));
  options.borrow_mut().push(("c", "C"));
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  assert!(row_focused(cx, 1), "the focused option keeps focus");
  keys(cx, "down");
  assert!(row_focused(cx, 2), "Down reaches the new option");
  keys(cx, "escape");
  assert!(!shown(cx, 0usize), "Escape still closes the list");
}

#[gpui::test]
fn a_long_menu_scrolls_to_the_row_the_keyboard_reaches(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    Menu::new("menu", Button::new("trigger", "File"))
      .items((0..30).map(|index| MenuItem::action(format!("Action {index}"), |_, _| {})))
      .into_any_element()
  });

  keys(cx, "tab enter end");
  draw(cx);
  assert!(row_focused(cx, 29));
  assert!(element(cx, 29usize).visible(), "the last row is in view");
}

#[gpui::test]
fn a_select_opens_scrolled_to_the_picked_option(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    Select::new("select")
      .options((0..30).map(|index| SelectOption::new(index.to_string(), format!("Option {index}"))))
      .value(Some("29"))
      .into_any_element()
  });

  keys(cx, "tab enter");
  draw(cx);
  assert!(row_focused(cx, 29));
  assert!(
    element(cx, 29usize).visible(),
    "the picked option is in view"
  );
}

#[gpui::test]
fn a_slider_fills_from_the_right_in_a_right_to_left_layout(cx: &mut TestAppContext) {
  let volume = Rc::new(RefCell::new(None::<Entity<SliderState>>));
  let (cx, _, _) = open(cx, {
    let volume = volume.clone();
    move |_, _, cx| {
      let state = volume
        .borrow_mut()
        .get_or_insert_with(|| {
          cx.new(|_| {
            SliderState::new()
              .min(0.0)
              .max(100.0)
              .step(1.0)
              .default_value(40.0)
          })
        })
        .clone();
      div()
        .w(px(200.0))
        .child(Slider::new(&state).label("Volume"))
        .into_any_element()
    }
  });
  cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
  draw(cx);
  let thumb = |cx: &mut VisualTestContext| {
    draw(cx);
    cx.update(|window, _| {
      snapshots(window)
        .into_iter()
        .find(|element| element.path().last() == Some(&ElementId::from(("slider-thumb", 0u32))))
        .expect("the thumb is drawn")
        .bounds()
        .center()
        .x
    })
  };

  assert_eq!(thumb(cx), px(120.0), "40% from the right edge");
  cx.simulate_click(point(px(190.0), px(32.0)), Modifiers::default());
  draw(cx);
  let value = cx.update(|_, cx| volume.borrow().as_ref().unwrap().read(cx).value().end());
  assert!(
    value < 10.0,
    "a click near the right edge is near the minimum: {value}"
  );
  let at = thumb(cx);
  assert!(at > px(180.0), "the thumb moves to the click: {at:?}");
}

#[gpui::test]
fn an_open_menu_or_select_closes_when_disabled(cx: &mut TestAppContext) {
  let disabled = Rc::new(Cell::new(false));
  let (cx, log, harness) = open(cx, {
    let disabled = disabled.clone();
    move |log, _, _| {
      let (action, option) = (log.clone(), log.clone());
      div()
        .flex()
        .flex_col()
        .child(
          Menu::new(
            "menu",
            Button::new("menu-trigger", "File").disabled(disabled.get()),
          )
          .items([MenuItem::action("Rename", move |_, _| {
            note(&action, "menu")
          })]),
        )
        .child(
          Select::new("select")
            .disabled(disabled.get())
            .options([SelectOption::new("a", "A")])
            .on_change(move |_, _, _| note(&option, "select")),
        )
        .into_any_element()
    }
  });

  for trigger in [
    ElementId::from("menu-trigger"),
    (ElementId::from("select"), "trigger").into(),
  ] {
    disabled.set(false);
    cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
    click(cx, trigger.clone());
    let row = element(cx, 0usize);
    disabled.set(true);
    cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
    draw(cx);
    assert!(!shown(cx, 0usize), "{trigger:?} closed when disabled");
    click_at(cx, &row);
  }
  assert!(logged(&log).is_empty(), "nothing ran: {:?}", logged(&log));
}

#[gpui::test]
fn focus_lands_on_a_row_that_can_be_picked_when_its_row_goes(cx: &mut TestAppContext) {
  let items = Rc::new(Cell::new(4));
  let (cx, _, harness) = open(cx, {
    let items = items.clone();
    move |_, _, _| {
      let all = [
        MenuItem::action("A", |_, _| {}),
        MenuItem::separator(),
        MenuItem::action("B", |_, _| {}).disabled(true),
        MenuItem::action("C", |_, _| {}),
      ];
      Menu::new("menu", Button::new("trigger", "File"))
        .items(all.into_iter().take(items.get()))
        .into_any_element()
    }
  });

  keys(cx, "tab enter end");
  assert!(row_focused(cx, 3));
  items.set(3);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  assert!(
    row_focused(cx, 0),
    "focus skips the disabled row and the separator"
  );
}

#[gpui::test]
fn a_menu_button_tells_assistive_technology_whether_its_menu_is_open(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .flex()
      .child(
        Menu::new("menu", Button::new("trigger", "File"))
          .items([MenuItem::action("Rename", |_, _| {})]),
      )
      .child(Button::new("save", "Save"))
      .into_any_element()
  });

  assert_eq!(element(cx, "trigger").expanded(), Some(false));
  click(cx, "trigger");
  assert_eq!(element(cx, "trigger").expanded(), Some(true));
  assert_eq!(
    element(cx, "save").expanded(),
    None,
    "a plain button has no such state"
  );
}

#[gpui::test]
fn focus_stays_on_its_option_when_one_before_it_goes(cx: &mut TestAppContext) {
  let options = Rc::new(RefCell::new(vec![
    ("a", "A"),
    ("b", "B"),
    ("c", "C"),
    ("d", "D"),
  ]));
  let (cx, log, harness) = open(cx, {
    let options = options.clone();
    move |log, _, _| {
      let log = log.clone();
      Select::new("select")
        .options(
          options
            .borrow()
            .iter()
            .map(|(value, label)| SelectOption::new(*value, *label)),
        )
        .on_change(move |value, _, _| note(&log, value.to_string()))
        .into_any_element()
    }
  });

  keys(cx, "tab enter down down");
  assert!(row_focused(cx, 2));
  options.borrow_mut().remove(0);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  assert!(row_focused(cx, 1), "C, now second, keeps focus");
  press(cx, "enter");
  assert_eq!(logged(&log), ["c"]);
}

#[gpui::test]
fn escape_still_closes_a_menu_left_with_nothing_to_pick(cx: &mut TestAppContext) {
  let left = Rc::new(Cell::new(false));
  let (cx, _, harness) = open(cx, {
    let left = left.clone();
    move |_, _, _| {
      let items = if left.get() {
        vec![MenuItem::action("A", |_, _| {}).disabled(true)]
      } else {
        vec![
          MenuItem::action("A", |_, _| {}).disabled(true),
          MenuItem::action("B", |_, _| {}),
        ]
      };
      Menu::new("menu", Button::new("trigger", "File"))
        .items(items)
        .into_any_element()
    }
  });

  keys(cx, "tab enter");
  assert!(row_focused(cx, 1));
  left.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  keys(cx, "escape");
  assert!(!shown(cx, 0usize), "Escape closes the menu");
}

#[gpui::test]
fn focus_stays_on_its_action_among_actions_with_one_label(cx: &mut TestAppContext) {
  let first_gone = Rc::new(Cell::new(false));
  let (cx, log, harness) = open(cx, {
    let first_gone = first_gone.clone();
    move |log, _, _| {
      let copy = |id: &'static str| {
        let log = log.clone();
        MenuItem::action("Copy", move |_, _| note(&log, id)).id(id)
      };
      let items: Vec<MenuItem> = ["first", "second", "third"]
        .into_iter()
        .filter(|id| !(first_gone.get() && *id == "first"))
        .map(copy)
        .collect();
      Menu::new("menu", Button::new("trigger", "Edit"))
        .items(items)
        .into_any_element()
    }
  });

  keys(cx, "tab enter down");
  assert!(row_focused(cx, 1));
  first_gone.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  assert!(
    row_focused(cx, 0),
    "the second action, now first, keeps focus"
  );
  press(cx, "enter");
  assert_eq!(logged(&log), ["second"]);
}

#[gpui::test]
fn focus_moved_off_a_removed_row_is_scrolled_into_view(cx: &mut TestAppContext) {
  let first_gone = Rc::new(Cell::new(false));
  let (cx, _, harness) = open(cx, {
    let first_gone = first_gone.clone();
    move |_, _, _| {
      let skip = usize::from(first_gone.get());
      Select::new("select")
        .options(
          (skip..30).map(|index| SelectOption::new(index.to_string(), format!("Option {index}"))),
        )
        .into_any_element()
    }
  });

  keys(cx, "tab enter");
  assert!(row_focused(cx, 0));
  first_gone.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  draw(cx);
  assert!(row_focused(cx, 28), "the last option takes focus");
  assert!(element(cx, 28usize).visible(), "and is in view");
}

#[gpui::test]
fn a_selected_menu_button_is_not_reported_open(cx: &mut TestAppContext) {
  use gpui_base::Selectable as _;
  let (cx, _, _) = open(cx, |_, _, _| {
    Menu::new("menu", Button::new("trigger", "File").selected(true))
      .items([MenuItem::action("Rename", |_, _| {})])
      .into_any_element()
  });

  assert_eq!(element(cx, "trigger").expanded(), Some(false));
  click(cx, "trigger");
  assert_eq!(element(cx, "trigger").expanded(), Some(true));
  keys(cx, "escape");
  assert_eq!(
    element(cx, "trigger").expanded(),
    Some(false),
    "closed again"
  );
}

#[gpui::test]
fn a_focused_row_pushed_down_by_new_rows_stays_in_view(cx: &mut TestAppContext) {
  let grown = Rc::new(Cell::new(false));
  let (cx, _, harness) = open(cx, {
    let grown = grown.clone();
    move |_, _, _| {
      let start = if grown.get() { 0 } else { 30 };
      Select::new("select")
        .options(
          (start..31).map(|index| SelectOption::new(index.to_string(), format!("Option {index}"))),
        )
        .into_any_element()
    }
  });

  keys(cx, "tab enter");
  assert!(row_focused(cx, 0));
  grown.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  draw(cx);
  assert!(
    row_focused(cx, 30),
    "the focused option keeps focus at its new place"
  );
  assert!(element(cx, 30usize).visible(), "and is in view");
}

#[gpui::test]
fn rows_added_after_the_focused_one_leave_the_scroll_alone(cx: &mut TestAppContext) {
  let grown = Rc::new(Cell::new(false));
  let (cx, _, harness) = open(cx, {
    let grown = grown.clone();
    move |_, _, _| {
      let end = if grown.get() { 31 } else { 30 };
      Select::new("select")
        .options(
          (0..end).map(|index| SelectOption::new(index.to_string(), format!("Option {index}"))),
        )
        .into_any_element()
    }
  });

  keys(cx, "tab enter");
  assert!(row_focused(cx, 0));
  let at = element(cx, 5usize).bounds().center();
  cx.simulate_event(gpui::ScrollEvent {
    position: at,
    delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-400.0))),
    ..Default::default()
  });
  draw(cx);
  assert!(
    !element(cx, 0usize).visible(),
    "the list scrolled away from the focused row"
  );
  grown.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  draw(cx);
  assert!(row_focused(cx, 0));
  assert!(
    !element(cx, 0usize).visible(),
    "and stays where it was scrolled to"
  );
}

#[gpui::test]
fn a_progress_bar_tells_assistive_technology_how_far_along_it_is(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .w(px(200.0))
      .child(
        brii::ProgressBar::new("upload")
          .progress(40.0)
          .label("Uploading photos"),
      )
      .child(
        brii::ProgressBar::new("sync")
          .indeterminate(true)
          .label("Syncing"),
      )
      .into_any_element()
  });

  let upload = element(cx, "upload");
  assert_eq!(upload.role(), Some(Role::ProgressIndicator));
  assert_eq!(upload.label(), Some("Uploading photos"));
  assert_eq!(upload.numeric_value(), Some(40.0));
  assert_eq!(
    element(cx, "sync").numeric_value(),
    None,
    "an unknown amount has no value"
  );
}

#[gpui::test]
fn a_spinner_says_what_is_loading(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .child(brii::Spinner::new("busy"))
      .child(brii::Spinner::new("orders").label("Loading orders"))
      .into_any_element()
  });

  assert!(by_role(cx, Role::ProgressIndicator, "Loading").is_some());
  assert!(by_role(cx, Role::ProgressIndicator, "Loading orders").is_some());
}

#[gpui::test]
fn a_banner_is_announced_by_tone_and_can_be_dismissed(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    div()
      .flex()
      .flex_col()
      .child(
        brii::Banner::new("saved")
          .tone(brii::Tone::Success)
          .title("Saved"),
      )
      .child(
        brii::Banner::new("failed")
          .tone(brii::Tone::Critical)
          .title("Payment failed")
          .on_dismiss(move |_, _| note(&log, "dismissed")),
      )
      .into_any_element()
  });

  assert_eq!(element(cx, "saved").role(), Some(Role::Status));
  assert_eq!(element(cx, "failed").role(), Some(Role::Alert));
  let dismiss = by_role(cx, Role::Button, "Dismiss").expect("the dismiss button");
  click_at(cx, &dismiss);
  assert_eq!(logged(&log), ["dismissed"]);
}

#[gpui::test]
fn a_tag_is_removed_by_its_button(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let design = log.clone();
    div()
      .flex()
      .child(brii::Tag::new("design", "Design").on_remove(move |_, _| note(&design, "design")))
      .child(
        brii::Tag::new("locked", "Locked")
          .disabled(true)
          .on_remove({
            let log = log.clone();
            move |_, _| note(&log, "locked")
          }),
      )
      .into_any_element()
  });

  let remove = by_role(cx, Role::Button, "Remove Design").expect("the remove button");
  click_at(cx, &remove);
  let locked = by_role(cx, Role::Button, "Remove Locked").expect("the disabled one");
  click_at(cx, &locked);
  assert_eq!(logged(&log), ["design"]);
}

#[gpui::test]
fn an_avatar_is_an_image_named_after_its_person(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    brii::Avatar::new("ada", "Ada Lovelace").into_any_element()
  });

  let ada = element(cx, "ada");
  assert_eq!(ada.role(), Some(Role::Image));
  assert_eq!(ada.label(), Some("Ada Lovelace"));
}

#[gpui::test]
fn feedback_and_media_reach_assistive_technology_without_clashing(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .flex()
      .flex_col()
      .children((0..2usize).map(|index| {
        brii::card()
          .title("Plan")
          .child(
            brii::Banner::new(("banner", index))
              .title("Note")
              .on_dismiss(|_, _| {}),
          )
          .child(brii::Tag::new(("tag", index), "Tag").on_remove(|_, _| {}))
          .child(brii::Avatar::new(("avatar", index), "Ada Lovelace"))
          .child(brii::Spinner::new(("spinner", index)))
          .child(brii::ProgressBar::new(("progress", index)).progress(10.0))
      }))
      .into_any_element()
  });
  cx.simulate_accessibility_activation();
  draw(cx);
}

fn shipping(log: &Log, value: Option<&'static str>) -> AnyElement {
  let log = log.clone();
  brii::RadioGroup::new("shipping")
    .label("Shipping")
    .options([
      brii::RadioOption::new("standard", "Standard").details("3 to 5 days"),
      brii::RadioOption::new("pickup", "Pickup").disabled(true),
      brii::RadioOption::new("express", "Express"),
    ])
    .value(value)
    .on_change(move |value, _, _| note(&log, value.to_string()))
    .into_any_element()
}

#[gpui::test]
fn a_radio_group_reports_the_picked_option(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| shipping(log, Some("standard")));

  click(cx, "express");
  click(cx, "pickup");
  assert_eq!(
    logged(&log),
    ["express"],
    "a disabled option can't be picked"
  );
  let express = by_role(cx, Role::RadioButton, "Express").expect("the option");
  assert_eq!(
    express.checked(),
    Some(false),
    "the app decides what is picked"
  );
  assert_eq!(
    by_role(cx, Role::RadioButton, "Standard").and_then(|radio| radio.checked()),
    Some(true)
  );
}

#[gpui::test]
fn the_arrow_keys_pick_the_next_radio_skipping_disabled_ones(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| shipping(log, Some("standard")));

  keys(cx, "tab");
  assert_eq!(
    element(cx, "standard").focused(),
    Some(true),
    "Tab reaches the picked one"
  );
  keys(cx, "down");
  assert_eq!(element(cx, "express").focused(), Some(true));
  assert_eq!(logged(&log), ["express"]);
}

#[gpui::test]
fn tabs_select_by_pointer_and_keyboard(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    brii::Tabs::new("orders")
      .tabs([
        brii::TabItem::new("all", "All"),
        brii::TabItem::new("archived", "Archived").disabled(true),
        brii::TabItem::new("open", "Open"),
      ])
      .selected("all")
      .on_select(move |value, _, _| note(&log, value.to_string()))
      .into_any_element()
  });

  let all = by_role(cx, Role::Tab, "All").expect("the tab");
  assert_eq!(all.selected(), Some(true));
  keys(cx, "tab");
  assert_eq!(
    element(cx, "all").focused(),
    Some(true),
    "Tab reaches the selected tab"
  );
  keys(cx, "right");
  assert_eq!(
    element(cx, "open").focused(),
    Some(true),
    "Right skips the disabled tab"
  );
  assert!(logged(&log).is_empty(), "moving focus does not select");
  press(cx, "enter");
  assert_eq!(logged(&log), ["open"]);

  click(cx, "archived");
  click(cx, "all");
  assert_eq!(
    logged(&log),
    ["open", "all"],
    "a disabled tab can't be selected"
  );
}

/// A button that opens a modal with two actions; closing it, in any way, notes why.
fn open_modal(cx: &mut TestAppContext) -> (&mut VisualTestContext, Log) {
  let open_now = Rc::new(Cell::new(false));
  let (cx, log, _) = open(cx, move |log, _, cx| {
    let view = cx.entity();
    let (opener, closer, cancel, delete) =
      (open_now.clone(), open_now.clone(), log.clone(), log.clone());
    let closed = log.clone();
    div()
      .child(Button::new("show", "Delete…").on_click(move |_, _, cx| {
        opener.set(true);
        view.update(cx, |_, cx| cx.notify());
      }))
      .child(
        brii::Modal::new("confirm")
          .open(open_now.get())
          .title("Delete the file?")
          .child(brii::paragraph("You can't undo this."))
          .actions([
            Button::new("cancel", "Cancel").on_click(move |_, _, _| note(&cancel, "cancel")),
            Button::new("delete", "Delete").on_click(move |_, _, _| note(&delete, "delete")),
          ])
          .on_close({
            let view = cx.entity();
            move |_, cx| {
              note(&closed, "close");
              closer.set(false);
              view.update(cx, |_, cx| cx.notify());
            }
          }),
      )
      .into_any_element()
  });
  (cx, log)
}

fn modal_shown(cx: &mut VisualTestContext) -> bool {
  by_role(cx, Role::Dialog, "Delete the file?").is_some_and(|modal| modal.visible())
}

#[gpui::test]
fn a_modal_opens_takes_focus_and_closes_with_escape(cx: &mut TestAppContext) {
  let (cx, log) = open_modal(cx);

  assert!(!modal_shown(cx));
  keys(cx, "tab");
  press(cx, "enter");
  assert!(modal_shown(cx), "the modal opens");
  let inside = |cx: &mut VisualTestContext| {
    ["close", "cancel", "delete"]
      .iter()
      .any(|id| element(cx, *id).focused() == Some(true))
  };
  keys(cx, "tab");
  assert!(inside(cx), "Tab moves inside the modal");
  for _ in 0..4 {
    keys(cx, "tab");
    assert!(inside(cx), "Tab past the last control stays inside");
  }
  for _ in 0..4 {
    keys(cx, "shift-tab");
    assert!(inside(cx), "Shift-Tab past the first control stays inside");
  }
  keys(cx, "escape");
  draw(cx);
  assert_eq!(logged(&log), ["close"]);
  assert!(!modal_shown(cx), "the app closed it");
  assert_eq!(
    element(cx, "show").focused(),
    Some(true),
    "focus goes back to the button"
  );
}

#[gpui::test]
fn a_modal_closes_from_its_button_and_its_backdrop_and_leaves_actions_to_the_app(
  cx: &mut TestAppContext,
) {
  let (cx, log) = open_modal(cx);

  click(cx, "show");
  assert!(modal_shown(cx));
  click(cx, "close");
  assert_eq!(logged(&log), ["close"]);

  click(cx, "show");
  cx.simulate_click(point(px(4.0), px(4.0)), Modifiers::default());
  draw(cx);
  assert_eq!(
    logged(&log),
    ["close", "close"],
    "a press on the backdrop closes it"
  );

  click(cx, "show");
  click(cx, "delete");
  assert_eq!(
    logged(&log),
    ["close", "close", "delete"],
    "an action runs and leaves it to the app"
  );
  assert!(modal_shown(cx));
}

#[gpui::test]
fn pagination_steps_between_pages_and_stops_at_the_ends(cx: &mut TestAppContext) {
  let page = Rc::new(Cell::new(1usize));
  let (cx, log, harness) = open(cx, {
    let page = page.clone();
    move |log, _, _| {
      let log = log.clone();
      brii::Pagination::new("pages")
        .page(page.get())
        .pages(3)
        .on_change(move |to, _, _| note(&log, to.to_string()))
        .into_any_element()
    }
  });

  assert_eq!(element(cx, "pages").role(), Some(Role::Navigation));
  click(cx, "previous");
  click(cx, "next");
  page.set(3);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  click(cx, "next");
  click(cx, "previous");
  assert_eq!(logged(&log), ["2", "2"], "neither end goes past itself");
  assert_eq!(element(cx, "next").disabled(), Some(true));
}

fn toaster(cx: &mut TestAppContext) -> &mut VisualTestContext {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .child(
        Button::new("save", "Save")
          .on_click(|_, window, cx| brii::toast(brii::Toast::new("Saved"), window, cx)),
      )
      .child(Button::new("pay", "Pay").on_click(|_, window, cx| {
        brii::toast(
          brii::Toast::new("Payment failed").tone(brii::Tone::Critical),
          window,
          cx,
        )
      }))
      .into_any_element()
  });
  cx
}

#[gpui::test]
fn a_toast_shows_and_goes_away_on_its_own(cx: &mut TestAppContext) {
  let cx = toaster(cx);

  click(cx, "save");
  let saved = by_role(cx, Role::Status, "Saved").expect("the toast shows");
  assert!(saved.visible());
  click(cx, "pay");
  assert!(
    by_role(cx, Role::Alert, "Payment failed").is_some(),
    "a critical toast is announced at once"
  );
  cx.executor().advance_clock(Duration::from_secs(6));
  draw(cx);
  assert!(
    by_role(cx, Role::Status, "Saved").is_none(),
    "its time is up"
  );
  assert!(by_role(cx, Role::Alert, "Payment failed").is_none());
}

#[gpui::test]
fn a_toast_closes_from_its_button(cx: &mut TestAppContext) {
  let cx = toaster(cx);

  click(cx, "save");
  let dismiss = by_role(cx, Role::Button, "Dismiss").expect("the dismiss button");
  click_at(cx, &dismiss);
  assert!(by_role(cx, Role::Status, "Saved").is_none());
  click(cx, "save");
  click(cx, "save");
  let shown = cx.update(|window, _| {
    snapshots(window)
      .iter()
      .filter(|element| element.role() == Some(Role::Status) && element.label() == Some("Saved"))
      .count()
  });
  assert_eq!(shown, 2, "the app still takes clicks while a toast shows");
}

#[gpui::test]
fn a_collapsible_opens_from_its_header_by_pointer_and_keyboard(cx: &mut TestAppContext) {
  let open_now = Rc::new(Cell::new(false));
  let (cx, log, harness) = open(cx, {
    let open_now = open_now.clone();
    move |log, _, _| {
      let log = log.clone();
      brii::Collapsible::new("more", "Advanced")
        .open(open_now.get())
        .on_toggle(move |open, _, _| note(&log, open.to_string()))
        .child(div().debug_selector(|| "inside".into()).size(px(10.0)))
        .into_any_element()
    }
  });

  draw(cx);
  assert!(cx.debug_bounds("inside").is_none());
  assert_eq!(element(cx, "header").expanded(), Some(false));
  click(cx, "header");
  open_now.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  assert!(cx.debug_bounds("inside").is_some());
  assert_eq!(element(cx, "header").expanded(), Some(true));
  press(cx, "enter");
  assert_eq!(
    logged(&log),
    ["true", "false"],
    "the header asks for the other state"
  );
}

#[gpui::test]
fn display_components_say_what_they_are(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .child(brii::Skeleton::new("loading").lines(3))
      .child(brii::InlineError::new("problem", "Pick a shipping option"))
      .child(brii::Thumbnail::new("shirt", "Blue shirt"))
      .child(
        brii::List::new("steps")
          .numbered(true)
          .child(brii::text("Add products"))
          .child(brii::text("Set up payments")),
      )
      .into_any_element()
  });
  draw(cx);

  assert_eq!(element(cx, "loading").role(), Some(Role::ProgressIndicator));
  assert_eq!(element(cx, "loading").label(), Some("Loading"));
  assert!(by_role(cx, Role::Alert, "Pick a shipping option").is_some());
  assert!(by_role(cx, Role::Image, "Blue shirt").is_some());
  assert_eq!(element(cx, "steps").role(), Some(Role::List));
  let items = cx.update(|window, _| {
    snapshots(window)
      .iter()
      .filter(|element| element.role() == Some(Role::ListItem))
      .count()
  });
  assert_eq!(items, 2);
}

#[gpui::test]
fn a_page_goes_back_from_its_header(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    brii::Page::new("order")
      .title("Order #1001")
      .back(move |_, _| note(&log, "back"))
      .child(
        brii::Layout::new("columns")
          .section(div().debug_selector(|| "main".into()).h(px(10.0)))
          .aside(div().debug_selector(|| "side".into()).h(px(10.0))),
      )
      .into_any_element()
  });

  let back = by_role(cx, Role::Button, "Back").expect("a back button");
  click_at(cx, &back);
  assert_eq!(logged(&log), ["back"]);
  draw(cx);
  let (main, side) = (
    cx.debug_bounds("main").unwrap(),
    cx.debug_bounds("side").unwrap(),
  );
  assert!(
    main.size.width > side.size.width,
    "the section is wider than the aside"
  );
}

#[gpui::test]
fn a_number_field_steps_within_its_range(cx: &mut TestAppContext) {
  let quantity = Rc::new(RefCell::new(None::<Entity<InputState>>));
  let (cx, _, _) = open(cx, {
    let quantity = quantity.clone();
    move |_, window, cx| {
      let state = quantity
        .borrow_mut()
        .get_or_insert_with(|| {
          cx.new(|cx| {
            InputState::new(window, cx)
              .step(1.0)
              .min(1.0)
              .max(3.0)
              .default_value("2")
          })
        })
        .clone();
      brii::NumberField::new(&state)
        .label("Quantity")
        .into_any_element()
    }
  });
  let state = quantity.borrow().clone().unwrap();
  let value = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).value().to_string());

  click(cx, "increment");
  assert_eq!(value(cx), "3");
  click(cx, "increment");
  assert_eq!(value(cx), "3", "it stops at the top");
  assert_eq!(element(cx, "increment").disabled(), Some(true));
  click(cx, "decrement");
  click(cx, "decrement");
  click(cx, "decrement");
  assert_eq!(value(cx), "1", "and at the bottom");
}

#[gpui::test]
fn a_button_group_picks_by_pointer_and_keyboard(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    brii::ButtonGroup::new("range")
      .items([
        brii::ButtonGroupItem::new("day", "Day"),
        brii::ButtonGroupItem::new("week", "Week"),
        brii::ButtonGroupItem::new("month", "Month").disabled(true),
      ])
      .selected("day")
      .on_select(move |value, _, _| note(&log, value.to_string()))
      .into_any_element()
  });

  keys(cx, "tab");
  assert_eq!(
    element(cx, "day").focused(),
    Some(true),
    "Tab enters on the selected one"
  );
  keys(cx, "right right");
  assert_eq!(
    element(cx, "day").focused(),
    Some(true),
    "focus skips the disabled one and wraps"
  );
  keys(cx, "right");
  press(cx, "enter");
  click(cx, "month");
  click(cx, "week");
  assert_eq!(
    logged(&log),
    ["week", "week"],
    "the disabled one is left out"
  );
}

#[gpui::test]
fn a_popover_opens_from_its_button_and_closes_with_escape(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    brii::Popover::new("filters", Button::new("open", "Filters"))
      .child(Checkbox::new("paid").label("Paid"))
      .into_any_element()
  });

  assert!(!shown(cx, "paid"));
  click(cx, "open");
  assert!(shown(cx, "paid"));
  assert_eq!(element(cx, "open").expanded(), Some(true));
  keys(cx, "escape");
  assert!(!shown(cx, "paid"));
}

#[gpui::test]
fn a_sheet_takes_focus_and_closes_like_a_modal(cx: &mut TestAppContext) {
  let open_now = Rc::new(Cell::new(false));
  let (cx, log, _) = open(cx, {
    let open_now = open_now.clone();
    move |log, _, cx| {
      let view = cx.entity();
      let (opener, closer) = (open_now.clone(), open_now.clone());
      let closed = log.clone();
      let reopen = view.clone();
      div()
        .size_full()
        .child(Button::new("edit", "Edit").on_click(move |_, _, cx| {
          opener.set(true);
          reopen.update(cx, |_, cx| cx.notify());
        }))
        .child(
          brii::Sheet::new("editor")
            .open(open_now.get())
            .title("Edit customer")
            .child(Button::new("save", "Save"))
            .on_close(move |_, cx| {
              note(&closed, "close");
              closer.set(false);
              view.update(cx, |_, cx| cx.notify());
            }),
        )
        .into_any_element()
    }
  });

  assert!(by_role(cx, Role::Dialog, "Edit customer").is_none());
  click(cx, "edit");
  draw(cx);
  assert!(by_role(cx, Role::Dialog, "Edit customer").is_some());
  let inside = |cx: &mut VisualTestContext| {
    ["close", "save"]
      .iter()
      .any(|id| element(cx, *id).focused() == Some(true))
  };
  for _ in 0..3 {
    keys(cx, "tab");
    assert!(inside(cx), "Tab stays inside");
  }
  for _ in 0..3 {
    keys(cx, "shift-tab");
    assert!(inside(cx), "Shift-Tab stays inside");
  }
  keys(cx, "escape");
  draw(cx);
  assert_eq!(logged(&log), ["close"]);
  assert!(by_role(cx, Role::Dialog, "Edit customer").is_none());
  assert_eq!(element(cx, "edit").focused(), Some(true), "focus goes back");

  click(cx, "edit");
  cx.simulate_click(point(px(4.0), px(300.0)), Modifiers::default());
  draw(cx);
  assert_eq!(
    logged(&log),
    ["close", "close"],
    "a press on the backdrop closes it"
  );
}

/// Builds an entity once, the first time the harness draws, and hands it back.
fn kept<T: 'static>(
  slot: &Rc<RefCell<Option<Entity<T>>>>,
  window: &mut Window,
  cx: &mut Context<Harness>,
  build: impl FnOnce(&mut Window, &mut Context<T>) -> T,
) -> Entity<T> {
  slot
    .borrow_mut()
    .get_or_insert_with(|| cx.new(|cx| build(window, cx)))
    .clone()
}

#[gpui::test]
fn a_data_table_asks_to_sort_by_a_heading(cx: &mut TestAppContext) {
  let sorted = Rc::new(Cell::new(None::<(usize, brii::SortDirection)>));
  let (cx, log, harness) = open(cx, {
    let sorted = sorted.clone();
    move |log, _, _| {
      let log = log.clone();
      brii::DataTable::new("orders")
        .label("Orders")
        .columns([
          brii::DataColumn::new("Order"),
          brii::DataColumn::new("Total").numeric().sortable(),
        ])
        .rows([["#1001", "$42.00"], ["#1002", "$18.50"]])
        .when_some(sorted.get(), |this, (column, direction)| {
          this.sort(column, direction)
        })
        .on_sort(move |(column, direction), _, _| note(&log, format!("{column} {direction:?}")))
        .into_any_element()
    }
  });

  assert_eq!(element(cx, "orders").role(), Some(Role::Table));
  let rows = cx.update(|window, _| {
    snapshots(window)
      .iter()
      .filter(|element| element.role() == Some(Role::Row))
      .count()
  });
  assert_eq!(rows, 3, "a row of headings and one per item");
  let sort = by_role(cx, Role::Button, "Sort by Total").expect("the sortable heading");
  click_at(cx, &sort);
  sorted.set(Some((1, brii::SortDirection::Ascending)));
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  let sort = by_role(cx, Role::Button, "Sort by Total").unwrap();
  click_at(cx, &sort);
  assert_eq!(logged(&log), ["1 Ascending", "1 Descending"]);
  assert!(
    by_role(cx, Role::Button, "Sort by Order").is_none(),
    "only sortable columns sort"
  );
}

#[gpui::test]
fn a_combobox_suggests_and_picks_from_the_keyboard_and_the_pointer(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<InputState>>));
  let (cx, log, _) = open(cx, {
    let slot = slot.clone();
    move |log, window, cx| {
      let state = kept(&slot, window, cx, InputState::new);
      let log = log.clone();
      brii::Combobox::new(&state)
        .label("Country")
        .options([
          brii::SelectOption::new("mx", "Mexico"),
          brii::SelectOption::new("ca", "Canada"),
          brii::SelectOption::new("ma", "Morocco"),
        ])
        .on_select(move |value, _, _| note(&log, value.to_string()))
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();
  let value = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).value().to_string());

  let field = by_role(cx, Role::ComboBox, "Country").expect("a labelled combobox");
  click_at(cx, &field);
  cx.simulate_input("co");
  draw(cx);
  assert!(by_role(cx, Role::ListBoxOption, "Mexico").is_some());
  assert!(
    by_role(cx, Role::ListBoxOption, "Canada").is_none(),
    "only what holds the text"
  );
  keys(cx, "down");
  keys(cx, "enter");
  draw(cx);
  assert_eq!(value(cx), "Morocco");
  assert!(!shown(cx, "options"), "picking closes the list");

  cx.update(|window, cx| state.update(cx, |state, cx| state.set_value("", window, cx)));
  cx.simulate_input("x");
  draw(cx);
  keys(cx, "escape");
  assert!(!shown(cx, "options"), "Escape closes the list");
  keys(cx, "down");
  let mexico = by_role(cx, Role::ListBoxOption, "Mexico").expect("Down opens it again");
  click_at(cx, &mexico);
  assert_eq!(value(cx), "Mexico");
  assert_eq!(logged(&log), ["ma", "mx"]);
}

#[gpui::test]
fn a_date_picker_opens_a_calendar_and_closes_on_the_pick(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, brii::CalendarState::new);
      brii::DatePicker::new("ship-on", &state)
        .label("Ship on")
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();

  assert!(!shown(cx, "calendar-panel"));
  click(cx, "trigger");
  assert!(shown(cx, "calendar-panel"));
  assert_eq!(element(cx, "ship-on").expanded(), Some(true));
  keys(cx, "escape");
  assert!(!shown(cx, "calendar-panel"), "Escape closes it");

  click(cx, "trigger");
  let day = cx.update(|window, _| {
    snapshots(window)
      .into_iter()
      .find(|element| element.label().is_some_and(|label| label.ends_with("-15")))
      .expect("the 15th")
  });
  click_at(cx, &day);
  draw(cx);
  assert!(!shown(cx, "calendar-panel"), "picking closes it");
  let picked = cx.update(|_, cx| state.read(cx).date().start().map(|date| date.day()));
  assert_eq!(picked, Some(15));
  assert_eq!(
    element(cx, "ship-on").focused(),
    Some(true),
    "focus goes back to the field"
  );
}

#[gpui::test]
fn a_color_picker_takes_a_swatch(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::ColorPickerState>>));
  let blue: gpui::Hsla = gpui::rgb(0x3366ff).into();
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, brii::ColorPickerState::new);
      brii::ColorPicker::new("accent", &state)
        .label("Accent")
        .swatches([gpui::red(), blue])
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();

  click(cx, "trigger");
  assert!(shown(cx, "color-panel"));
  click(cx, ("swatch", 1usize));
  let picked = cx.update(|_, cx| state.read(cx).value());
  assert_eq!(picked.map(|color| color.to_rgb()), Some(blue.to_rgb()));
  keys(cx, "escape");
  assert!(!shown(cx, "color-panel"));
}

#[gpui::test]
fn a_press_on_a_toast_stays_on_the_toast(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    div()
      .size_full()
      .relative()
      .child(
        div()
          .id("under")
          .absolute()
          .inset_0()
          .on_click(move |_, _, _| note(&log, "under")),
      )
      .child(
        Button::new("save", "Save")
          .on_click(|_, window, cx| brii::toast(brii::Toast::new("Saved"), window, cx)),
      )
      .into_any_element()
  });

  click(cx, "save");
  // The press on Save reaches the area under it too; only the presses on the toast count.
  log.borrow_mut().clear();
  let saved = by_role(cx, Role::Status, "Saved").expect("the toast");
  click_at(cx, &saved);
  let dismiss = by_role(cx, Role::Button, "Dismiss").expect("its dismiss button");
  click_at(cx, &dismiss);
  assert!(
    !logged(&log).contains(&"under".to_string()),
    "what is under the toast is not pressed"
  );
}

#[gpui::test]
fn a_tall_modal_keeps_its_actions_on_screen(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    brii::Modal::new("long")
      .open(true)
      .title("Terms")
      .child(div().h(px(3000.0)))
      .actions([Button::new("agree", "Agree")])
      .on_close(|_, _| {})
      .into_any_element()
  });
  draw(cx);

  let viewport = cx.update(|window, _| window.viewport_size());
  let agree = element(cx, "agree").bounds();
  assert!(
    agree.bottom() <= viewport.height,
    "the actions are inside the window"
  );
  let close = element(cx, "close").bounds();
  assert!(close.top() >= px(0.0), "and so is the close button");
}

#[gpui::test]
fn a_toast_dismissed_by_pointer_leaves_focus_in_the_modal(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    brii::Modal::new("m")
      .open(true)
      .title("Edit")
      .child(
        Button::new("notify", "Notify")
          .on_click(|_, window, cx| brii::toast(brii::Toast::new("Sent"), window, cx)),
      )
      .actions([Button::new("done", "Done")])
      .on_close(|_, _| {})
      .into_any_element()
  });
  draw(cx);

  click(cx, "notify");
  let dismiss = by_role(cx, Role::Button, "Dismiss").expect("the toast's dismiss button");
  click_at(cx, &dismiss);
  assert!(
    by_role(cx, Role::Status, "Sent").is_none(),
    "the toast closed"
  );
  assert!(
    by_role(cx, Role::Dialog, "Edit").is_some(),
    "the modal stays open"
  );
  keys(cx, "tab");
  let inside = ["close", "notify", "done"]
    .iter()
    .any(|id| element(cx, *id).focused() == Some(true));
  assert!(inside, "Tab still stays inside the modal");
}

#[gpui::test]
fn closing_a_panel_leaves_focus_in_the_panel_that_took_it(cx: &mut TestAppContext) {
  // (modal open, sheet open)
  let state = Rc::new(Cell::new((false, false)));
  let (cx, _, _) = open(cx, {
    let state = state.clone();
    move |_, _, cx| {
      let view = cx.entity();
      let (modal_open, sheet_open) = state.get();
      let set = |next: (bool, bool)| {
        let (state, view) = (state.clone(), view.clone());
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
          state.set(next);
          view.update(cx, |_, cx| cx.notify());
        }
      };
      div()
        .size_full()
        .child(Button::new("start", "Start").on_click(set((true, false))))
        .child(
          brii::Modal::new("first")
            .open(modal_open)
            .title("First")
            .child(Button::new("next", "Next").on_click(set((true, true))))
            .on_close(|_, _| {}),
        )
        .child(
          brii::Sheet::new("second")
            .open(sheet_open)
            .title("Second")
            .child(Button::new("finish", "Finish").on_click(set((false, true))))
            .on_close(|_, _| {}),
        )
        .into_any_element()
    }
  });

  keys(cx, "tab");
  press(cx, "enter");
  draw(cx);
  click(cx, "next");
  draw(cx);
  click(cx, "finish");
  draw(cx);
  draw(cx);
  assert_ne!(
    element(cx, "start").focused(),
    Some(true),
    "the closed modal does not take focus back out of the sheet"
  );
  assert!(
    focus_within(cx, "brii::components::sheet::Sheet"),
    "the sheet has focus before Tab"
  );
  keys(cx, "tab");
  assert!(
    focus_within(cx, "brii::components::sheet::Sheet"),
    "and it is the sheet: Tab stays inside it"
  );
}

/// Whether the focused control is inside an element whose path holds `name`.
fn focus_within(cx: &mut VisualTestContext, name: &'static str) -> bool {
  draw(cx);
  cx.update(|window, _| {
    snapshots(window).into_iter().any(|element| {
      element.try_focused().ok().flatten() == Some(true)
        && element.path().contains(&ElementId::Name(name.into()))
    })
  })
}

#[gpui::test]
fn escape_closes_only_the_inner_sheet(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (outer, inner) = (log.clone(), log.clone());
    div()
      .size_full()
      .child(
        brii::Sheet::new("outer")
          .open(true)
          .title("Outer")
          .child(
            brii::Sheet::new("inner")
              .open(true)
              .title("Inner")
              .child(Button::new("inner-button", "Inner"))
              .on_close(move |_, _| note(&inner, "inner")),
          )
          .on_close(move |_, _| note(&outer, "outer")),
      )
      .into_any_element()
  });
  draw(cx);
  draw(cx);

  keys(cx, "escape");
  assert_eq!(logged(&log), ["inner"]);
}

#[gpui::test]
fn a_sheet_in_a_modal_shows_over_it(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    brii::Modal::new("m")
      .open(true)
      .title("Order")
      .child(
        brii::Sheet::new("s")
          .open(true)
          .title("Details")
          .child(Button::new("inside", "Inside").on_click(move |_, _, _| note(&log, "inside")))
          .on_close(|_, _| {}),
      )
      .on_close(|_, _| {})
      .into_any_element()
  });
  draw(cx);
  draw(cx);

  click(cx, "inside");
  assert_eq!(
    logged(&log),
    ["inside"],
    "the sheet's button takes the press"
  );
}

#[gpui::test]
fn a_number_field_names_its_steps_and_honors_disabled(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<InputState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, |window, cx| {
        InputState::new(window, cx).step(1.0).default_value("2")
      });
      brii::NumberField::new(&state)
        .label("Quantity")
        .disabled(true)
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();

  assert_eq!(element(cx, "decrement").label(), Some("Decrease value"));
  assert_eq!(element(cx, "increment").label(), Some("Increase value"));
  cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
  cx.simulate_input("5");
  draw(cx);
  let value = cx.update(|_, cx| state.read(cx).value().to_string());
  assert_eq!(value, "2", "the editor takes no typing while disabled");
}

#[gpui::test]
fn pagination_moves_focus_with_the_arrow_keys(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    brii::Pagination::new("pages")
      .page(2)
      .pages(3)
      .on_change(|_, _, _| {})
      .into_any_element()
  });

  keys(cx, "tab");
  assert_eq!(element(cx, "previous").focused(), Some(true));
  keys(cx, "right");
  assert_eq!(element(cx, "next").focused(), Some(true));
  keys(cx, "left");
  assert_eq!(element(cx, "previous").focused(), Some(true));
}

#[gpui::test]
fn built_in_titles_are_headings(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .child(brii::Page::new("page").title("Orders"))
      .child(brii::card().title("Customer"))
      .child(brii::EmptyState::new("empty").heading("No returns yet"))
      .into_any_element()
  });
  draw(cx);

  for title in ["Orders", "Customer", "No returns yet"] {
    assert!(
      by_role(cx, Role::Heading, title).is_some(),
      "{title} is a heading"
    );
  }
}

#[gpui::test]
fn a_narrow_layout_keeps_its_columns_inside(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .w(px(320.0))
      .child(
        brii::Layout::new("cols")
          .section(div().debug_selector(|| "main".into()).h(px(10.0)))
          .aside(div().debug_selector(|| "side".into()).h(px(10.0))),
      )
      .into_any_element()
  });
  draw(cx);

  let main = cx.debug_bounds("main").unwrap();
  assert!(
    main.size.width <= px(320.0),
    "the section fits: {:?}",
    main.size.width
  );
}

fn open_combobox(
  cx: &mut TestAppContext,
  options: Vec<brii::SelectOption>,
) -> (&mut VisualTestContext, Entity<InputState>) {
  let slot = Rc::new(RefCell::new(None::<Entity<InputState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, InputState::new);
      brii::Combobox::new(&state)
        .label("Country")
        .options(options.clone())
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();
  let field = by_role(cx, Role::ComboBox, "Country").expect("the combobox");
  click_at(cx, &field);
  (cx, state)
}

#[gpui::test]
fn a_dismissed_combobox_opens_again_once_the_text_changes(cx: &mut TestAppContext) {
  let options = vec![
    brii::SelectOption::new("mx", "Mexico"),
    brii::SelectOption::new("ma", "Morocco"),
  ];
  let (cx, _) = open_combobox(cx, options);

  cx.simulate_input("co");
  keys(cx, "escape");
  assert!(!shown(cx, "options"));
  keys(cx, "backspace");
  assert!(shown(cx, "options"), "a new text opens it");
  cx.simulate_input("o");
  draw(cx);
  assert!(
    shown(cx, "options"),
    "typing the dismissed text again keeps it open"
  );
}

#[gpui::test]
fn a_combobox_tells_whether_its_list_is_open(cx: &mut TestAppContext) {
  let (cx, _) = open_combobox(cx, vec![brii::SelectOption::new("mx", "Mexico")]);

  cx.simulate_input("m");
  draw(cx);
  let field = by_role(cx, Role::ComboBox, "Country").unwrap();
  assert_eq!(field.expanded(), Some(true));
  keys(cx, "escape");
  let field = by_role(cx, Role::ComboBox, "Country").unwrap();
  assert_eq!(field.expanded(), Some(false));
}

#[gpui::test]
fn a_combobox_scrolls_to_the_highlighted_option(cx: &mut TestAppContext) {
  let options = (0..30)
    .map(|ix| brii::SelectOption::new(format!("c{ix}"), format!("Country {ix}")))
    .collect();
  let (cx, _) = open_combobox(cx, options);

  cx.simulate_input("country");
  draw(cx);
  for _ in 0..20 {
    keys(cx, "down");
  }
  let active = by_role(cx, Role::ListBoxOption, "Country 20").unwrap();
  assert!(active.visible(), "the highlighted option is in view");
}

#[gpui::test]
fn a_date_picker_closes_on_a_pick_of_the_same_day_and_leaves_focus_on_outside_changes(
  cx: &mut TestAppContext,
) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, brii::CalendarState::new);
      div()
        .child(Button::new("elsewhere", "Elsewhere"))
        .child(brii::DatePicker::new("ship-on", &state).label("Ship on"))
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();
  let fifteenth = |cx: &mut VisualTestContext| {
    cx.update(|window, _| {
      snapshots(window)
        .into_iter()
        .find(|element| element.label().is_some_and(|label| label.ends_with("-15")))
        .expect("the 15th")
    })
  };

  for _ in 0..2 {
    click(cx, "trigger");
    let day = fifteenth(cx);
    click_at(cx, &day);
    draw(cx);
    assert!(
      !shown(cx, "calendar-panel"),
      "each pick closes it, the same day too"
    );
  }

  click(cx, "elsewhere");
  cx.update(|window, cx| {
    state.update(cx, |state, cx| {
      let date = state.today().tomorrow().expect("a next day");
      state.set_date(date, window, cx)
    })
  });
  draw(cx);
  draw(cx);
  assert_eq!(
    element(cx, "elsewhere").focused(),
    Some(true),
    "a change from the app takes no focus"
  );
}

#[gpui::test]
fn a_picker_trigger_closes_its_open_panel(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, brii::CalendarState::new);
      brii::DatePicker::new("ship-on", &state).into_any_element()
    }
  });

  click(cx, "trigger");
  assert!(shown(cx, "calendar-panel"));
  // A frame between the press and the release, as on a real screen.
  // Its left edge, on the border and the padding.
  let bounds = element(cx, "trigger").bounds();
  let at = point(bounds.left() + px(1.0), bounds.center().y);
  cx.simulate_event(gpui::MouseDownEvent {
    button: gpui::MouseButton::Left,
    position: at,
    modifiers: Modifiers::default(),
    click_count: 1,
    first_mouse: false,
  });
  draw(cx);
  cx.simulate_event(gpui::MouseUpEvent {
    button: gpui::MouseButton::Left,
    position: at,
    modifiers: Modifiers::default(),
    click_count: 1,
  });
  assert!(!shown(cx, "calendar-panel"), "the trigger closes it");
}

#[gpui::test]
fn a_color_picker_drops_an_unapplied_preview_and_hands_focus_back(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::ColorPickerState>>));
  let blue: gpui::Hsla = gpui::rgb(0x3366ff).into();
  let red = gpui::red();
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, |window, cx| {
        brii::ColorPickerState::new(window, cx).default_value(blue)
      });
      brii::ColorPicker::new("accent", &state)
        .label("Accent")
        .swatches([red, red.opacity(0.5)])
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();

  click(cx, "trigger");
  cx.update(|window, cx| state.update(cx, |state, cx| state.preview_color(red, window, cx)));
  keys(cx, "escape");
  let shown_color = cx.update(|_, cx| state.read(cx).displayed_color());
  assert_eq!(
    shown_color.map(|c| c.to_rgb()),
    Some(blue.to_rgb()),
    "Escape drops the preview"
  );

  // Colors that differ only in how see-through they are: see `same_color`'s unit test.
  click(cx, "trigger");
  click(cx, ("swatch", 1usize));
  draw(cx);
  assert!(!shown(cx, "color-panel"));
  press(cx, "enter");
  assert!(
    shown(cx, "color-panel"),
    "focus went back to the picker, so Enter opens it"
  );
}

#[gpui::test]
fn closing_a_sheet_opened_with_a_modal_leaves_focus_in_the_modal(cx: &mut TestAppContext) {
  // (modal open, sheet open)
  let state = Rc::new(Cell::new((false, false)));
  let (cx, _, _) = open(cx, {
    let state = state.clone();
    move |_, _, cx| {
      let view = cx.entity();
      let (modal_open, sheet_open) = state.get();
      let set = |next: (bool, bool)| {
        let (state, view) = (state.clone(), view.clone());
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
          state.set(next);
          view.update(cx, |_, cx| cx.notify());
        }
      };
      div()
        .size_full()
        .child(Button::new("start", "Start").on_click(set((true, true))))
        .child(
          brii::Modal::new("first")
            .open(modal_open)
            .title("First")
            .child(Button::new("stay", "Stay"))
            .on_close(|_, _| {}),
        )
        .child(
          brii::Sheet::new("second")
            .open(sheet_open)
            .title("Second")
            .child(Button::new("finish", "Finish"))
            .on_close({
              let (state, view) = (state.clone(), view.clone());
              move |_, cx| {
                state.set((true, false));
                view.update(cx, |_, cx| cx.notify());
              }
            }),
        )
        .into_any_element()
    }
  });

  keys(cx, "tab");
  press(cx, "enter");
  draw(cx);
  draw(cx);
  assert!(
    focus_within(cx, "brii::components::sheet::Sheet"),
    "the sheet has focus, not the modal"
  );
  keys(cx, "escape");
  assert_eq!(
    state.get(),
    (true, false),
    "Escape closed the sheet opened last"
  );
  draw(cx);
  draw(cx);
  assert_ne!(
    element(cx, "start").focused(),
    Some(true),
    "focus is not behind the modal"
  );
  keys(cx, "tab");
  let inside = focus_within(cx, "brii::components::modal::Modal");
  assert!(inside, "Tab moves within the modal");
}

#[gpui::test]
fn closing_a_sheet_opened_with_another_leaves_focus_in_the_other(cx: &mut TestAppContext) {
  // (modal open, sheet open)
  let state = Rc::new(Cell::new((false, false)));
  let (cx, _, _) = open(cx, {
    let state = state.clone();
    move |_, _, cx| {
      let view = cx.entity();
      let (modal_open, sheet_open) = state.get();
      let set = |next: (bool, bool)| {
        let (state, view) = (state.clone(), view.clone());
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
          state.set(next);
          view.update(cx, |_, cx| cx.notify());
        }
      };
      div()
        .size_full()
        .child(Button::new("start", "Start").on_click(set((true, true))))
        .child(
          brii::Sheet::new("first")
            .open(modal_open)
            .title("First")
            .child(Button::new("stay", "Stay"))
            .on_close(|_, _| {}),
        )
        .child(
          brii::Sheet::new("second")
            .open(sheet_open)
            .title("Second")
            .child(Button::new("finish", "Finish"))
            .on_close({
              let (state, view) = (state.clone(), view.clone());
              move |_, cx| {
                state.set((true, false));
                view.update(cx, |_, cx| cx.notify());
              }
            }),
        )
        .into_any_element()
    }
  });

  keys(cx, "tab");
  press(cx, "enter");
  draw(cx);
  draw(cx);
  // Both sheets look alike to a query; Escape reaching the second one shows it has focus.
  keys(cx, "escape");
  assert_eq!(
    state.get(),
    (true, false),
    "Escape closed the sheet opened last"
  );
  draw(cx);
  draw(cx);
  assert_ne!(
    element(cx, "start").focused(),
    Some(true),
    "focus is not behind the first sheet"
  );
  keys(cx, "tab");
  let inside = cx.update(|window, _| {
    snapshots(window).into_iter().any(|element| {
      element.try_focused().ok().flatten() == Some(true)
        && element.path().contains(&ElementId::Name("first".into()))
    })
  });
  assert!(inside, "Tab moves within the first sheet");
}

#[gpui::test]
fn a_date_picker_lets_an_outside_press_keep_its_focus(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let input = Rc::new(RefCell::new(None::<Entity<InputState>>));
  let (cx, _, _) = open(cx, {
    let (slot, input) = (slot.clone(), input.clone());
    move |_, window, cx| {
      let state = kept(&slot, window, cx, brii::CalendarState::new);
      let note = kept(&input, window, cx, InputState::new);
      div()
        .flex()
        .flex_col()
        .gap(px(400.0))
        .child(brii::DatePicker::new("ship-on", &state))
        .child(brii::TextField::new(&note).label("Note"))
        .into_any_element()
    }
  });

  click(cx, "trigger");
  let note = by_role(cx, Role::TextInput, "Note").expect("the note field");
  click_at(cx, &note);
  draw(cx);
  assert!(!shown(cx, "calendar-panel"));
  let note = by_role(cx, Role::TextInput, "Note").unwrap();
  assert_eq!(
    note.focused(),
    Some(true),
    "focus stays where the press put it"
  );
}

#[gpui::test]
fn a_date_picker_follows_a_new_calendar(cx: &mut TestAppContext) {
  let first = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let second = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let use_second = Rc::new(Cell::new(false));
  let (cx, _, harness) = open(cx, {
    let (first, second, use_second) = (first.clone(), second.clone(), use_second.clone());
    move |_, window, cx| {
      let slot = if use_second.get() { &second } else { &first };
      let state = kept(slot, window, cx, brii::CalendarState::new);
      brii::DatePicker::new("ship-on", &state).into_any_element()
    }
  });

  use_second.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  click(cx, "trigger");
  let day = cx.update(|window, _| {
    snapshots(window)
      .into_iter()
      .find(|element| element.label().is_some_and(|label| label.ends_with("-15")))
      .expect("the 15th")
  });
  click_at(cx, &day);
  draw(cx);
  assert!(
    !shown(cx, "calendar-panel"),
    "a pick on the new calendar closes it"
  );
}

#[gpui::test]
fn escape_in_a_combobox_closes_only_its_list(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<InputState>>));
  let (cx, log, _) = open(cx, {
    let slot = slot.clone();
    move |log, window, cx| {
      let state = kept(&slot, window, cx, InputState::new);
      let log = log.clone();
      brii::Modal::new("m")
        .open(true)
        .title("Ship")
        .child(
          brii::Combobox::new(&state)
            .label("Country")
            .options([brii::SelectOption::new("mx", "Mexico")]),
        )
        .on_close(move |_, _| note(&log, "close"))
        .into_any_element()
    }
  });
  draw(cx);

  let field = by_role(cx, Role::ComboBox, "Country").unwrap();
  click_at(cx, &field);
  cx.simulate_input("m");
  draw(cx);
  assert!(shown(cx, "options"));
  keys(cx, "escape");
  assert!(!shown(cx, "options"));
  assert!(logged(&log).is_empty(), "the modal stays open");
}

#[gpui::test]
fn a_reopened_combobox_starts_at_the_top(cx: &mut TestAppContext) {
  let options = (0..30)
    .map(|ix| brii::SelectOption::new(format!("c{ix}"), format!("Country {ix}")))
    .collect();
  let (cx, state) = open_combobox(cx, options);

  cx.simulate_input("country");
  draw(cx);
  for _ in 0..20 {
    keys(cx, "down");
  }
  keys(cx, "enter");
  cx.update(|window, cx| state.update(cx, |state, cx| state.set_value("country", window, cx)));
  draw(cx);
  draw(cx);
  let first = by_role(cx, Role::ListBoxOption, "Country 0").expect("the list again");
  assert!(first.visible(), "the first option is in view");
}

#[gpui::test]
fn pagination_arrows_follow_a_right_to_left_layout(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    brii::Pagination::new("pages")
      .page(2)
      .pages(3)
      .on_change(|_, _, _| {})
      .into_any_element()
  });
  cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
  draw(cx);

  let previous = element(cx, "previous").bounds();
  let next = element(cx, "next").bounds();
  assert!(previous.left() > next.left(), "previous is on the right");
  keys(cx, "tab");
  assert_eq!(element(cx, "previous").focused(), Some(true));
  keys(cx, "left");
  assert_eq!(
    element(cx, "next").focused(),
    Some(true),
    "Left goes on to next"
  );
}

#[gpui::test]
fn scrolling_reaches_what_a_toast_covers(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .id("page")
      .size_full()
      .overflow_y_scroll()
      .child(
        Button::new("save", "Save")
          .on_click(|_, window, cx| brii::toast(brii::Toast::new("Saved"), window, cx)),
      )
      .child(div().debug_selector(|| "tall".into()).h(px(5000.0)))
      .into_any_element()
  });

  click(cx, "save");
  let toast = by_role(cx, Role::Status, "Saved").expect("the toast");
  let before = cx.debug_bounds("tall").unwrap().top();
  cx.simulate_event(gpui::ScrollEvent {
    position: toast.bounds().center(),
    delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-200.0))),
    modifiers: Modifiers::default(),
    touch_phase: gpui::TouchPhase::Moved,
    source: gpui::ScrollSource::Pointer,
  });
  draw(cx);
  let after = cx.debug_bounds("tall").unwrap().top();
  assert!(after < before, "the page scrolled: {before:?} to {after:?}");
}

#[gpui::test]
fn a_date_picker_opens_from_the_keyboard(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, brii::CalendarState::new);
      brii::DatePicker::new("ship-on", &state)
        .label("Ship on")
        .into_any_element()
    }
  });

  for key in ["enter", "space", "down"] {
    keys(cx, "tab");
    assert_eq!(element(cx, "ship-on").focused(), Some(true));
    press(cx, key);
    assert!(shown(cx, "calendar-panel"), "{key} opens it");
    keys(cx, "escape");
    assert!(!shown(cx, "calendar-panel"));
    cx.update(|window, cx| window.blur(cx));
  }
}

#[gpui::test]
fn enter_picks_a_day_in_a_date_picker_inside_a_modal(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let (cx, log, _) = open(cx, {
    let slot = slot.clone();
    move |log, window, cx| {
      let state = kept(&slot, window, cx, brii::CalendarState::new);
      let log = log.clone();
      brii::Modal::new("m")
        .open(true)
        .title("Ship")
        .child(brii::DatePicker::new("ship-on", &state).label("Ship on"))
        .on_close(move |_, _| note(&log, "close"))
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();
  draw(cx);

  click(cx, "trigger");
  assert!(shown(cx, "calendar-panel"));
  // GPUI's own keystroke path, which gives the calendar its key.
  keys(cx, "enter");
  draw(cx);
  let picked = cx.update(|_, cx| state.read(cx).date().start());
  assert!(picked.is_some(), "Enter picked the day");
  assert!(!shown(cx, "calendar-panel"));
  assert!(logged(&log).is_empty(), "the modal stays open");
}

fn open_color_picker(
  cx: &mut TestAppContext,
) -> (&mut VisualTestContext, Entity<brii::ColorPickerState>) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::ColorPickerState>>));
  let blue: gpui::Hsla = gpui::rgb(0x3366ff).into();
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, |window, cx| {
        brii::ColorPickerState::new(window, cx).default_value(blue)
      });
      brii::ColorPicker::new("accent", &state)
        .label("Accent")
        .swatches([gpui::red(), gpui::green()])
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();
  (cx, state)
}

#[gpui::test]
fn enter_on_a_swatch_picks_its_color(cx: &mut TestAppContext) {
  let (cx, state) = open_color_picker(cx);

  click(cx, "trigger");
  // Tab from the open picker reaches the first swatch.
  keys(cx, "tab");
  press(cx, "enter");
  draw(cx);
  let value = cx.update(|_, cx| state.read(cx).value());
  assert_eq!(
    value.map(|c| c.to_rgb()),
    Some(gpui::red().to_rgb()),
    "Enter picked red"
  );
}

#[gpui::test]
fn closing_a_color_picker_restores_its_hex_field(cx: &mut TestAppContext) {
  let (cx, state) = open_color_picker(cx);

  click(cx, "trigger");
  let hex = cx.update(|_, cx| state.read(cx).hex_input().clone());
  cx.update(|window, cx| hex.update(cx, |input, cx| input.set_value("#12", window, cx)));
  keys(cx, "escape");
  let text = cx.update(|_, cx| hex.read(cx).value().to_string());
  assert_eq!(
    text.to_uppercase(),
    "#3366FF",
    "the field shows the color again"
  );
}

#[gpui::test]
fn a_color_picker_trigger_closes_its_open_panel(cx: &mut TestAppContext) {
  let (cx, _) = open_color_picker(cx);

  click(cx, "trigger");
  assert!(shown(cx, "color-panel"));
  let bounds = element(cx, "trigger").bounds();
  let at = point(bounds.left() + px(1.0), bounds.center().y);
  cx.simulate_event(gpui::MouseDownEvent {
    button: gpui::MouseButton::Left,
    position: at,
    modifiers: Modifiers::default(),
    click_count: 1,
    first_mouse: false,
  });
  draw(cx);
  cx.simulate_event(gpui::MouseUpEvent {
    button: gpui::MouseButton::Left,
    position: at,
    modifiers: Modifiers::default(),
    click_count: 1,
  });
  assert!(!shown(cx, "color-panel"), "the trigger closes it");
}

#[gpui::test]
fn dismissing_a_toast_over_a_modal_keeps_the_modal_in_charge(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    div()
      .size_full()
      .child(Button::new("outside", "Outside"))
      .child(
        brii::Modal::new("m")
          .open(true)
          .title("Edit")
          .child(
            Button::new("notify", "Notify")
              .on_click(|_, window, cx| brii::toast(brii::Toast::new("Sent"), window, cx)),
          )
          // Tall enough to reach under the toast.
          .child(div().h(px(2000.0)))
          .actions([Button::new("done", "Done")])
          .on_close(move |_, _| note(&log, "close")),
      )
      .into_any_element()
  });
  draw(cx);

  click(cx, "notify");
  let dismiss = by_role(cx, Role::Button, "Dismiss").expect("the toast's dismiss button");
  let modal = by_role(cx, Role::Dialog, "Edit").expect("the modal");
  assert!(
    modal.bounds().intersects(&dismiss.bounds()),
    "the toast is over the modal"
  );
  let at = dismiss.bounds().center();
  cx.simulate_event(gpui::MouseDownEvent {
    button: gpui::MouseButton::Left,
    position: at,
    modifiers: Modifiers::default(),
    click_count: 1,
    first_mouse: false,
  });
  draw(cx);
  cx.simulate_event(gpui::MouseUpEvent {
    button: gpui::MouseButton::Left,
    position: at,
    modifiers: Modifiers::default(),
    click_count: 1,
  });
  draw(cx);
  assert!(
    by_role(cx, Role::Status, "Sent").is_none(),
    "the toast closed"
  );
  assert!(logged(&log).is_empty(), "the press did not reach the modal");

  let inside = |cx: &mut VisualTestContext| focus_within(cx, "brii::components::modal::Modal");
  for key in [
    "tab",
    "tab",
    "tab",
    "tab",
    "shift-tab",
    "shift-tab",
    "shift-tab",
    "shift-tab",
  ] {
    keys(cx, key);
    assert!(inside(cx), "{key} stays inside the modal");
    assert_ne!(element(cx, "outside").focused(), Some(true));
  }
  keys(cx, "escape");
  assert_eq!(logged(&log), ["close"], "Escape still reaches the modal");
}

#[gpui::test]
fn closing_a_color_picker_keeps_a_see_through_hex(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::ColorPickerState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let state = kept(&slot, window, cx, |window, cx| {
        brii::ColorPickerState::new(window, cx).default_value(gpui::red().opacity(0.5))
      });
      brii::ColorPicker::new("accent", &state).into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();

  click(cx, "trigger");
  keys(cx, "escape");
  let hex = cx.update(|_, cx| state.read(cx).hex_input().read(cx).value().to_string());
  assert_eq!(hex.to_uppercase(), "#FF000080", "the field keeps the alpha");
}

#[gpui::test]
fn disabling_an_open_picker_closes_it_for_good(cx: &mut TestAppContext) {
  let disabled = Rc::new(Cell::new(false));
  let calendar = Rc::new(RefCell::new(None::<Entity<brii::CalendarState>>));
  let color = Rc::new(RefCell::new(None::<Entity<brii::ColorPickerState>>));
  let (cx, _, harness) = open(cx, {
    let (disabled, calendar, color) = (disabled.clone(), calendar.clone(), color.clone());
    move |_, window, cx| {
      let calendar = kept(&calendar, window, cx, brii::CalendarState::new);
      let color = kept(&color, window, cx, brii::ColorPickerState::new);
      div()
        .flex()
        .gap(px(400.0))
        .child(brii::DatePicker::new("ship-on", &calendar).disabled(disabled.get()))
        .child(brii::ColorPicker::new("accent", &color).disabled(disabled.get()))
        .into_any_element()
    }
  });
  let set = |cx: &mut VisualTestContext, value: bool| {
    disabled.set(value);
    cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
    draw(cx);
  };

  let triggers = cx.update(|window, _| {
    snapshots(window)
      .into_iter()
      .filter(|element| element.path().last() == Some(&ElementId::Name("trigger".into())))
      .map(|element| element.bounds().center())
      .collect::<Vec<_>>()
  });
  let mut triggers = triggers;
  // Left to right: the date picker, then the color picker.
  triggers.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
  assert_eq!(triggers.len(), 2, "both pickers' triggers");
  for (at, panel) in triggers.into_iter().zip(["calendar-panel", "color-panel"]) {
    cx.simulate_click(at, Modifiers::default());
    draw(cx);
    assert!(shown(cx, panel));
    set(cx, true);
    assert!(!shown(cx, panel));
    set(cx, false);
    assert!(!shown(cx, panel), "{panel} stays closed once enabled again");
  }
}

#[gpui::test]
fn disabling_a_color_picker_restores_its_hex_field(cx: &mut TestAppContext) {
  let disabled = Rc::new(Cell::new(false));
  let slot = Rc::new(RefCell::new(None::<Entity<brii::ColorPickerState>>));
  let (cx, _, harness) = open(cx, {
    let (disabled, slot) = (disabled.clone(), slot.clone());
    move |_, window, cx| {
      let state = kept(&slot, window, cx, |window, cx| {
        brii::ColorPickerState::new(window, cx).default_value(gpui::Hsla::from(gpui::rgb(0x3366ff)))
      });
      brii::ColorPicker::new("accent", &state)
        .disabled(disabled.get())
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();

  click(cx, "trigger");
  let hex = cx.update(|_, cx| state.read(cx).hex_input().clone());
  cx.update(|window, cx| hex.update(cx, |input, cx| input.set_value("#12", window, cx)));
  disabled.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  let text = cx.update(|_, cx| hex.read(cx).value().to_string());
  assert_eq!(text.to_uppercase(), "#3366FF");
}

fn open_range(
  cx: &mut TestAppContext,
  disabled: bool,
) -> (&mut VisualTestContext, Entity<SliderState>) {
  let slot = Rc::new(RefCell::new(None::<Entity<SliderState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, _, cx| {
      let state = slot
        .borrow_mut()
        .get_or_insert_with(|| {
          cx.new(|_| {
            SliderState::new()
              .min(0.0)
              .max(100.0)
              .step(1.0)
              .default_value(20.0..80.0)
          })
        })
        .clone();
      div()
        .w(px(200.0))
        .child(
          brii::RangeSlider::new(&state)
            .label("Price")
            .disabled(disabled),
        )
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().expect("the slider is drawn");
  (cx, state)
}

fn range(cx: &mut VisualTestContext, state: &Entity<SliderState>) -> (f32, f32) {
  cx.update(|_, cx| {
    let value = state.read(cx).value();
    (value.start(), value.end())
  })
}

#[gpui::test]
fn a_range_slider_names_each_thumb_with_its_bounds(cx: &mut TestAppContext) {
  let (cx, _) = open_range(cx, false);

  let low = by_role(cx, Role::Slider, "Price minimum").expect("the low thumb");
  assert_eq!(low.numeric_value(), Some(20.0));
  let high = by_role(cx, Role::Slider, "Price maximum").expect("the high thumb");
  assert_eq!(high.numeric_value(), Some(80.0));
}

#[gpui::test]
fn each_range_thumb_moves_with_its_own_keys_and_stops_at_the_other(cx: &mut TestAppContext) {
  let (cx, state) = open_range(cx, false);

  keys(cx, "tab");
  keys(cx, "right");
  assert_eq!(range(cx, &state), (21.0, 80.0), "Right moves the low thumb");
  keys(cx, "end");
  assert_eq!(
    range(cx, &state),
    (80.0, 80.0),
    "the low thumb stops at the high one"
  );
  keys(cx, "home");
  keys(cx, "tab");
  keys(cx, "pagedown");
  assert_eq!(
    range(cx, &state),
    (0.0, 70.0),
    "PageDown moves the high thumb ten steps"
  );
  keys(cx, "home");
  assert_eq!(
    range(cx, &state),
    (0.0, 0.0),
    "the high thumb stops at the low one"
  );
}

#[gpui::test]
fn a_press_on_the_range_track_moves_the_nearer_thumb(cx: &mut TestAppContext) {
  let (cx, state) = open_range(cx, false);

  // The label is 18px tall and the track sits under it, 4px down, 20px tall.
  cx.simulate_click(point(px(190.0), px(32.0)), Modifiers::default());
  draw(cx);
  let (low, high) = range(cx, &state);
  assert_eq!(low, 20.0);
  assert!(high > 90.0, "the high thumb moved: {high}");
}

#[gpui::test]
fn thumbs_both_at_the_maximum_part_with_a_drag_down(cx: &mut TestAppContext) {
  let (cx, state) = open_range(cx, false);
  cx.update(|window, cx| state.update(cx, |state, cx| state.set_value(100.0..100.0, window, cx)));
  draw(cx);

  let at = by_role(cx, Role::Slider, "Price minimum")
    .expect("the low thumb")
    .bounds()
    .center();
  cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
  // The first move starts the drag; the ones after it move the thumb.
  let to = point(px(100.0), at.y);
  for x in [at.x - px(10.0), to.x] {
    cx.simulate_mouse_move(
      point(x, at.y),
      Some(gpui::MouseButton::Left),
      Modifiers::default(),
    );
  }
  cx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::default());
  draw(cx);
  let (low, high) = range(cx, &state);
  assert!(low < 60.0, "the low thumb moved down: {low}");
  assert_eq!(high, 100.0);

  keys(cx, "left");
  let (moved, _) = range(cx, &state);
  assert_eq!(moved, low - 1.0, "the dragged low thumb has focus");
}

#[gpui::test]
fn a_press_on_a_range_thumb_gives_it_focus(cx: &mut TestAppContext) {
  let (cx, state) = open_range(cx, false);

  keys(cx, "tab");
  let high = by_role(cx, Role::Slider, "Price maximum").expect("the high thumb");
  click_at(cx, &high);
  keys(cx, "right");
  assert_eq!(
    range(cx, &state),
    (20.0, 81.0),
    "Right moves the thumb pressed last"
  );
}

#[gpui::test]
fn range_thumbs_keep_their_place_in_the_tab_order(cx: &mut TestAppContext) {
  let states = Rc::new(RefCell::new(None::<[Entity<SliderState>; 2]>));
  let (cx, _, _) = open(cx, {
    let states = states.clone();
    move |_, _, cx| {
      let [price, size] = states
        .borrow_mut()
        .get_or_insert_with(|| {
          [
            cx.new(|_| {
              SliderState::new()
                .min(0.0)
                .max(100.0)
                .default_value(40.0..60.0)
            }),
            // Both thumbs at the maximum, where the low one has a stand-in drawn over them.
            cx.new(|_| {
              SliderState::new()
                .min(0.0)
                .max(10.0)
                .default_value(10.0..10.0)
            }),
          ]
        })
        .clone();
      div()
        .w(px(200.0))
        .flex()
        .flex_col()
        .child(Button::new("before", "Before"))
        .child(brii::RangeSlider::new(&price).label("Price"))
        .child(brii::RangeSlider::new(&size).label("Size"))
        .child(Button::new("after", "After"))
        .into_any_element()
    }
  });
  let [price, size] = states.borrow().clone().expect("the sliders");

  keys(cx, "tab");
  assert_eq!(element(cx, "before").focused(), Some(true));
  // Left moves only the thumb that has focus, so each step shows where focus went.
  for want in [
    ((39.0, 60.0), (10.0, 10.0)),
    ((39.0, 59.0), (10.0, 10.0)),
    ((39.0, 59.0), (9.0, 10.0)),
    ((39.0, 59.0), (9.0, 9.0)),
  ] {
    keys(cx, "tab");
    keys(cx, "left");
    assert_eq!((range(cx, &price), range(cx, &size)), want);
  }
  keys(cx, "tab");
  assert_eq!(element(cx, "after").focused(), Some(true));
}

#[gpui::test]
fn range_thumb_keys_keep_to_a_new_maximum(cx: &mut TestAppContext) {
  let (cx, state) = open_range(cx, false);
  cx.update(|window, cx| {
    state.update(cx, |state, cx| {
      state.set_value(50.0..80.0, window, cx);
      state.set_max(40.0, window, cx);
    })
  });
  draw(cx);

  // Both thumbs sit above the new maximum.
  keys(cx, "tab");
  keys(cx, "tab");
  keys(cx, "left");
  assert_eq!(
    range(cx, &state),
    (50.0, 80.0),
    "the high thumb has nowhere to go: it would land under the low one or over the maximum"
  );
  keys(cx, "shift-tab");
  keys(cx, "end");
  assert_eq!(
    range(cx, &state),
    (40.0, 80.0),
    "End takes the low thumb to the maximum"
  );
}

#[gpui::test]
fn a_disabled_range_slider_takes_no_focus(cx: &mut TestAppContext) {
  let (cx, state) = open_range(cx, true);

  keys(cx, "tab");
  keys(cx, "right");
  assert_eq!(range(cx, &state), (20.0, 80.0));
}

fn open_drop_zone(cx: &mut TestAppContext, disabled: bool) -> (&mut VisualTestContext, Log) {
  let (cx, log, _) = open(cx, move |log, _, _| {
    let log = log.clone();
    brii::DropZone::new("images")
      .label("Product images")
      .hint("PNG or JPG")
      .accept(["png", "jpg"])
      .disabled(disabled)
      .on_drop(move |files, _, _| {
        let name = |path: &std::path::PathBuf| path.display().to_string();
        let accepted: Vec<_> = files.accepted.iter().map(name).collect();
        let rejected: Vec<_> = files.rejected.iter().map(name).collect();
        note(
          &log,
          format!("{} | {}", accepted.join(","), rejected.join(",")),
        )
      })
      .into_any_element()
  });
  (cx, log)
}

fn drop_files(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>, names: &[&str]) {
  let paths = gpui::ExternalPaths(names.iter().map(std::path::PathBuf::from).collect());
  cx.simulate_event(gpui::FileDropEvent::Entered {
    position: at,
    paths,
  });
  cx.simulate_event(gpui::FileDropEvent::Pending { position: at });
  cx.simulate_event(gpui::FileDropEvent::Submit { position: at });
  draw(cx);
}

#[gpui::test]
fn a_drop_zone_takes_the_kinds_it_accepts(cx: &mut TestAppContext) {
  let (cx, log) = open_drop_zone(cx, false);

  let zone = by_role(cx, Role::Button, "Product images").expect("the zone");
  assert_eq!(zone.description(), Some("PNG or JPG"));
  drop_files(cx, zone.bounds().center(), &["a.png", "b.pdf", "c.jpg"]);
  assert_eq!(
    logged(&log),
    ["a.png | b.pdf,c.jpg"],
    "one file, of the kinds it takes"
  );
}

#[gpui::test]
fn a_drop_zone_opens_the_file_dialog_from_the_pointer_and_the_keyboard(cx: &mut TestAppContext) {
  let (cx, log) = open_drop_zone(cx, false);

  let zone = by_role(cx, Role::Button, "Product images").expect("the zone");
  click_at(cx, &zone);
  assert!(cx.did_prompt_for_paths(), "a press opens the dialog");
  cx.simulate_path_prompt_response(|options| {
    assert!(options.files && !options.multiple);
    assert_eq!(
      options.prompt, None,
      "the confirm button keeps the system's word"
    );
    Some(vec!["photo.jpg".into()])
  });
  cx.run_until_parked();
  assert_eq!(logged(&log), ["photo.jpg | "]);

  keys(cx, "tab");
  press(cx, "space");
  assert!(cx.did_prompt_for_paths(), "Space opens it too");
  cx.simulate_path_prompt_response(|_| None);
  cx.run_until_parked();
  assert_eq!(
    logged(&log),
    ["photo.jpg | "],
    "a canceled dialog brings nothing"
  );
}

#[gpui::test]
fn a_disabled_drop_zone_takes_nothing(cx: &mut TestAppContext) {
  let (cx, log) = open_drop_zone(cx, true);

  let zone = by_role(cx, Role::Button, "Product images").expect("the zone");
  drop_files(cx, zone.bounds().center(), &["a.png"]);
  click_at(cx, &zone);
  assert!(!cx.did_prompt_for_paths());
  assert!(logged(&log).is_empty());
}

#[gpui::test]
fn a_range_slider_turns_a_single_value_into_a_range(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<SliderState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, _, cx| {
      let state = slot
        .borrow_mut()
        .get_or_insert_with(|| {
          cx.new(|_| {
            SliderState::new()
              .min(0.0)
              .max(100.0)
              .step(1.0)
              .default_value(40.0)
          })
        })
        .clone();
      brii::RangeSlider::new(&state)
        .label("Price")
        .into_any_element()
    }
  });
  let state = slot.borrow().clone().unwrap();

  draw(cx);
  assert_eq!(range(cx, &state), (0.0, 40.0));
  let low = by_role(cx, Role::Slider, "Price minimum").unwrap();
  assert_eq!(
    low.numeric_value(),
    Some(0.0),
    "the low thumb is at the minimum"
  );
  keys(cx, "tab");
  keys(cx, "right");
  assert_eq!(
    range(cx, &state),
    (1.0, 40.0),
    "the low thumb moves on its own"
  );
}

#[gpui::test]
fn a_drop_zone_disabled_while_its_dialog_is_open_takes_nothing(cx: &mut TestAppContext) {
  let disabled = Rc::new(Cell::new(false));
  let (cx, log, harness) = open(cx, {
    let disabled = disabled.clone();
    move |log, _, _| {
      let log = log.clone();
      brii::DropZone::new("images")
        .label("Product images")
        .disabled(disabled.get())
        .on_drop(move |_, _, _| note(&log, "dropped"))
        .into_any_element()
    }
  });

  let zone = by_role(cx, Role::Button, "Product images").expect("the zone");
  click_at(cx, &zone);
  assert!(cx.did_prompt_for_paths());
  disabled.set(true);
  cx.update(|_, cx| harness.update(cx, |_, cx| cx.notify()));
  draw(cx);
  cx.simulate_path_prompt_response(|_| Some(vec!["photo.jpg".into()]));
  cx.run_until_parked();
  assert!(logged(&log).is_empty(), "the picked file is not taken");
}

/// Whether a text reading `content` is drawn, as assistive technology hears it.
fn text_shown(cx: &mut VisualTestContext, content: &str) -> bool {
  cx.simulate_accessibility_activation();
  draw(cx);
  let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default());
  tree.contains(&format!("\"value\": {content:?}"))
}

/// An index table of orders whose picked rows live in `picked`.
fn open_orders(
  cx: &mut TestAppContext,
  picked: Rc<RefCell<Vec<usize>>>,
) -> (&mut VisualTestContext, Log) {
  let (cx, log, _) = open(cx, move |log, _, _| {
    let (picked, log) = (picked.clone(), log.clone());
    let selected = picked.borrow().clone();
    brii::IndexTable::new("orders")
      .label("Orders")
      .resource_name("order", "orders")
      .columns([
        brii::DataColumn::new("Order"),
        brii::DataColumn::new("Total").numeric(),
      ])
      .rows([["#1001", "$42.00"], ["#1002", "$18.50"], ["#1003", "$7.25"]])
      .selected(selected)
      .on_select(move |next, _, _| {
        note(&log, format!("{next:?}"));
        *picked.borrow_mut() = next.clone();
      })
      .bulk_actions([Button::new("archive", "Archive").into_any_element()])
      .into_any_element()
  });
  (cx, log)
}

#[gpui::test]
fn an_index_table_picks_rows_one_at_a_time_or_all_together(cx: &mut TestAppContext) {
  let picked = Rc::new(RefCell::new(Vec::new()));
  let (cx, log) = open_orders(cx, picked.clone());

  assert!(
    by_role(cx, Role::Button, "Archive").is_none(),
    "no bar while nothing is picked"
  );
  let row = by_role(cx, Role::CheckBox, "Select #1002").expect("a box per row, named for it");
  click_at(cx, &row);
  assert_eq!(logged(&log), ["[1]"]);

  let all = by_role(cx, Role::CheckBox, "Select all orders").expect("the box for all rows");
  assert_eq!(all.indeterminate(), Some(true), "some rows are picked");
  assert!(text_shown(cx, "1 selected"));
  assert!(
    by_role(cx, Role::Button, "Archive").is_some(),
    "the bulk actions show"
  );

  click_at(cx, &all);
  let all = by_role(cx, Role::CheckBox, "Select all orders").expect("the box for all rows");
  assert_eq!(all.checked(), Some(true));
  assert!(text_shown(cx, "3 selected"));
  click_at(cx, &all);
  assert_eq!(logged(&log), ["[1]", "[0, 1, 2]", "[]"]);
}

#[gpui::test]
fn an_index_table_without_a_listener_has_no_boxes(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    brii::IndexTable::new("orders")
      .resource_name("order", "orders")
      .columns([brii::DataColumn::new("Order")])
      .rows([["#1001"]])
      .into_any_element()
  });

  assert!(by_role(cx, Role::CheckBox, "Select all orders").is_none());
  assert!(by_role(cx, Role::CheckBox, "Select #1001").is_none());
  assert!(text_shown(cx, "#1001"));
}

/// A resource list of customers whose picked rows live in `picked`.
fn open_customers<'a>(
  cx: &'a mut TestAppContext,
  picked: Rc<RefCell<Vec<usize>>>,
  names: &'static [&'static str],
) -> (&'a mut VisualTestContext, Log) {
  let (cx, log, _) = open(cx, move |log, _, _| {
    let (picked, select_log) = (picked.clone(), log.clone());
    let selected = picked.borrow().clone();
    let items = names.iter().map(|name| {
      let log = log.clone();
      brii::ResourceItem::new(*name)
        .details("Decatur, USA")
        .on_open(move |_, _| note(&log, format!("open {name}")))
    });
    brii::ResourceList::new("customers")
      .resource_name("customer", "customers")
      .items(items)
      .selected(selected)
      .on_select(move |next, _, _| {
        note(&select_log, format!("{next:?}"));
        *picked.borrow_mut() = next.clone();
      })
      .bulk_actions([Button::new("tag", "Add tag").into_any_element()])
      .into_any_element()
  });
  (cx, log)
}

#[gpui::test]
fn a_resource_list_counts_its_rows_and_opens_one_by_its_name(cx: &mut TestAppContext) {
  let (cx, log) = open_customers(cx, Rc::default(), &["Mae Jemison", "Ellen Ochoa"]);

  assert!(text_shown(cx, "Showing 2 customers"));
  assert!(text_shown(cx, "Decatur, USA"));
  let open = by_role(cx, Role::Button, "Ellen Ochoa").expect("the name opens the row");
  click_at(cx, &open);
  assert_eq!(logged(&log), ["open Ellen Ochoa"]);
}

#[gpui::test]
fn a_resource_list_picks_rows_and_shows_its_bulk_actions(cx: &mut TestAppContext) {
  let picked = Rc::new(RefCell::new(Vec::new()));
  let (cx, log) = open_customers(cx, picked, &["Mae Jemison", "Ellen Ochoa"]);

  let mae = by_role(cx, Role::CheckBox, "Select Mae Jemison").expect("a box per row");
  click_at(cx, &mae);
  assert!(text_shown(cx, "1 selected"));
  assert!(
    !text_shown(cx, "Showing 2 customers"),
    "the count gives way to the picked"
  );
  assert!(by_role(cx, Role::Button, "Add tag").is_some());
  let all = by_role(cx, Role::CheckBox, "Select all customers").expect("the box for all");
  assert_eq!(all.indeterminate(), Some(true));
  click_at(cx, &all);
  assert_eq!(logged(&log), ["[0]", "[0, 1]"]);
}

#[gpui::test]
fn an_empty_resource_list_says_so(cx: &mut TestAppContext) {
  let (cx, _) = open_customers(cx, Rc::default(), &[]);

  assert!(text_shown(cx, "No customers found"));
  assert!(text_shown(cx, "Showing 0 customers"));
  let all = by_role(cx, Role::CheckBox, "Select all customers").expect("the box for all");
  assert_eq!(all.disabled(), Some(true), "there is nothing to pick");
}

#[gpui::test]
fn filters_remove_one_tag_or_clear_them_all(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, window, cx| {
    let query = window.use_keyed_state("query", cx, |window, cx| {
      gpui_base::input::InputState::new(window, cx).placeholder("Search customers")
    });
    let (remove, clear) = (log.clone(), log.clone());
    brii::Filters::new("filters", &query)
      .child(Button::new("status", "Status"))
      .applied([
        brii::AppliedFilter::new("status", "Status: Paid"),
        brii::AppliedFilter::new("country", "Country: USA"),
      ])
      .on_remove(move |key, _, _| note(&remove, format!("remove {key}")))
      .on_clear_all(move |_, _| note(&clear, "clear"))
      .into_any_element()
  });

  assert!(by_role(cx, Role::TextInput, "Search customers").is_some());
  assert!(
    by_role(cx, Role::Button, "Status").is_some(),
    "the app's own controls show"
  );
  let remove = by_role(cx, Role::Button, "Remove Country: USA").expect("a tag per filter");
  click_at(cx, &remove);
  let clear = by_role(cx, Role::Button, "Clear all").expect("a button to clear them");
  click_at(cx, &clear);
  assert_eq!(logged(&log), ["remove country", "clear"]);
}

#[gpui::test]
fn filters_with_none_in_use_offer_nothing_to_clear(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, window, cx| {
    let query = window.use_keyed_state("query", cx, |window, cx| {
      gpui_base::input::InputState::new(window, cx).placeholder("Search customers")
    });
    brii::Filters::new("filters", &query)
      .on_clear_all(|_, _| {})
      .into_any_element()
  });

  assert!(by_role(cx, Role::Button, "Clear all").is_none());
}

#[gpui::test]
fn two_lists_and_two_tables_side_by_side_each_reach_assistive_technology(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    let list = |id: &'static str, name: &'static str| {
      brii::ResourceList::new(id)
        .resource_name("customer", "customers")
        .items([brii::ResourceItem::new(name)])
        .selected([0])
        .on_select(|_, _, _| {})
    };
    let table = |id: &'static str, order: &'static str| {
      brii::IndexTable::new(id)
        .resource_name("order", "orders")
        .columns([brii::DataColumn::new("Order")])
        .rows([[order]])
        .selected([0])
        .on_select(|_, _, _| {})
    };
    div()
      .flex()
      .flex_col()
      .child(list("first", "Mae Jemison"))
      .child(list("second", "Ellen Ochoa"))
      .child(brii::ResourceList::new("empty-a").resource_name("customer", "customers"))
      .child(brii::ResourceList::new("empty-b").resource_name("customer", "customers"))
      .child(table("orders-a", "#1001"))
      .child(table("orders-b", "#1002"))
      .into_any_element()
  });

  // Each has its own nodes: a repeated one would stop the draw.
  assert!(text_shown(cx, "1 selected"));
  assert!(text_shown(cx, "No customers found"));
  let boxes = cx.update(|window, _| {
    snapshots(window)
      .into_iter()
      .filter(|node| {
        node.role() == Some(Role::CheckBox)
          && node
            .label()
            .is_some_and(|label| label.starts_with("Select all"))
      })
      .count()
  });
  assert_eq!(boxes, 4, "a box for all rows in each list and table");
}

#[gpui::test]
fn a_selection_without_a_listener_shows_nothing_picked(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .flex()
      .flex_col()
      .child(
        brii::ResourceList::new("customers")
          .resource_name("customer", "customers")
          .items([brii::ResourceItem::new("Mae Jemison")])
          .selected([0])
          .bulk_actions([Button::new("tag", "Add tag").into_any_element()]),
      )
      .child(
        brii::IndexTable::new("orders")
          .columns([brii::DataColumn::new("Order")])
          .rows([["#1001"]])
          .selected([0])
          .bulk_actions([Button::new("archive", "Archive").into_any_element()]),
      )
      .into_any_element()
  });

  assert!(
    !text_shown(cx, "1 selected"),
    "nothing can be picked, so nothing is"
  );
  assert!(text_shown(cx, "Showing 1 customer"));
  assert!(by_role(cx, Role::Button, "Add tag").is_none());
  assert!(by_role(cx, Role::Button, "Archive").is_none());
}

#[gpui::test]
fn an_index_table_ignores_picks_past_its_rows_and_has_nothing_to_pick_when_empty(
  cx: &mut TestAppContext,
) {
  let (cx, _, _) = open(cx, |_, _, _| {
    let table = |id: &'static str| {
      brii::IndexTable::new(id)
        .columns([brii::DataColumn::new("Order")])
        .on_select(|_, _, _| {})
    };
    div()
      .flex()
      .flex_col()
      .child(
        table("one")
          .resource_name("order", "orders")
          .rows([["#1001"]])
          .selected([0, 5]),
      )
      .child(table("none").resource_name("draft", "drafts"))
      .into_any_element()
  });

  assert!(
    text_shown(cx, "1 selected"),
    "the pick past the rows does not count"
  );
  let all = by_role(cx, Role::CheckBox, "Select all orders").expect("the box for all rows");
  assert_eq!(all.checked(), Some(true), "the one row is all of them");
  let none = by_role(cx, Role::CheckBox, "Select all drafts").expect("the box for all rows");
  assert_eq!(none.disabled(), Some(true), "there is nothing to pick");
}

#[gpui::test]
fn a_video_thumbnail_plays_from_the_pointer_and_the_keyboard(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    div()
      .w(px(320.0))
      .child(
        brii::VideoThumbnail::new("tour", "Product tour")
          .length(83)
          .watched(40)
          .on_play(move |_, _| note(&log, "play")),
      )
      .into_any_element()
  });

  let video = by_role(cx, Role::Button, "Play Product tour").expect("the still is one button");
  assert_eq!(
    video.description(),
    Some("1 minute, 23 seconds"),
    "the length in words"
  );
  assert!(text_shown(cx, "1:23"));
  keys(cx, "tab");
  press(cx, "enter");
  assert_eq!(logged(&log), ["play"], "Tab reaches it and Enter plays");
  click_at(cx, &video);
  assert_eq!(logged(&log), ["play", "play"]);
}

#[gpui::test]
fn a_media_card_has_a_heading_its_actions_and_a_dismiss_button(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (action, dismiss) = (log.clone(), log.clone());
    div()
      .w(px(560.0))
      .flex()
      .flex_col()
      .child(
        brii::MediaCard::new("tip")
          .title("Get to know the editor")
          .description("A short tour of the tools you will use most.")
          .image("https://example.com/editor.png", "The editor")
          .actions([Button::new("start", "Start the tour")
            .on_click(move |_, _, _| note(&action, "start"))
            .into_any_element()])
          .on_dismiss(move |_, _| note(&dismiss, "dismiss")),
      )
      .child(
        brii::MediaCard::new("plain")
          .title("Decorated")
          .image("https://example.com/pattern.png", "")
          .portrait(true),
      )
      .into_any_element()
  });

  assert!(by_role(cx, Role::Heading, "Get to know the editor").is_some());
  assert!(by_role(cx, Role::Heading, "Decorated").is_some());
  assert!(text_shown(
    cx,
    "A short tour of the tools you will use most."
  ));
  assert!(
    by_role(cx, Role::Image, "The editor").is_some(),
    "the picture is named by its alt"
  );
  let images = cx.update(|window, _| {
    snapshots(window)
      .into_iter()
      .filter(|node| node.role() == Some(Role::Image))
      .count()
  });
  assert_eq!(images, 1, "a picture with no alt stays out of the way");
  let start = by_role(cx, Role::Button, "Start the tour").expect("the action");
  click_at(cx, &start);
  let dismiss = by_role(cx, Role::Button, "Dismiss").expect("a close button");
  click_at(cx, &dismiss);
  assert_eq!(logged(&log), ["start", "dismiss"]);
  assert!(by_role(cx, Role::Button, "Dismiss").is_some());
}

#[gpui::test]
fn a_text_area_takes_several_lines_and_is_named_for_assistive_technology(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::TextareaState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let note = slot
        .borrow_mut()
        .get_or_insert_with(|| {
          cx.new(|cx| {
            brii::TextareaState::new(window, cx)
              .auto_grow(3, 6)
              .placeholder("Add a note")
          })
        })
        .clone();
      div()
        .w(px(320.0))
        .flex()
        .flex_col()
        .child(brii::TextArea::new(&note).label("Note"))
        .into_any_element()
    }
  });
  let note = slot.borrow().clone().expect("the field is drawn");

  let field = by_role(cx, Role::MultilineTextInput, "Note").expect("a labelled multi-line input");
  assert_eq!(field.placeholder(), Some("Add a note"));
  click_at(cx, &field);
  cx.simulate_input("First line");
  keys(cx, "enter");
  cx.simulate_input("Second line");
  draw(cx);
  assert_eq!(
    cx.update(|_, cx| note.read(cx).value()).as_ref(),
    "First line\nSecond line",
    "Enter starts a new line"
  );
}

#[gpui::test]
fn a_time_field_is_named_by_its_label_and_takes_typed_and_stepped_times(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::TimeFieldState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let start = slot
        .borrow_mut()
        .get_or_insert_with(|| cx.new(|cx| brii::TimeFieldState::new(window, cx)))
        .clone();
      brii::TimeField::new("start", &start)
        .label("Starts at")
        .details("In your local time.")
        .into_any_element()
    }
  });
  let start = slot.borrow().clone().expect("the field is drawn");

  assert!(
    by_role(cx, Role::Group, "Starts at").is_some(),
    "the label names the field"
  );
  assert!(
    text_shown(cx, "In your local time."),
    "assistive technology reads the details"
  );
  let input = cx.update(|window, _| {
    snapshots(window)
      .into_iter()
      .find(|element| element.role() == Some(Role::TimeInput))
      .expect("a time input")
  });
  click_at(cx, &input);
  keys(cx, "0 9 3 0");
  assert_eq!(
    cx.update(|_, cx| start.read(cx).time()),
    brii::Time::new(9, 30, 0, 0).unwrap()
  );
  keys(cx, "up");
  assert_eq!(
    cx.update(|_, cx| start.read(cx).time()),
    brii::Time::new(9, 31, 0, 0).unwrap(),
    "Up steps the part in focus"
  );
}

#[gpui::test]
fn a_pin_input_fills_its_boxes_and_says_when_the_code_is_complete(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::OtpState>>));
  let log = Log::default();
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    let log = log.clone();
    move |_, window, cx| {
      let code = slot
        .borrow_mut()
        .get_or_insert_with(|| {
          let code = cx.new(|cx| brii::OtpState::new(4, window, cx));
          let log = log.clone();
          cx.subscribe(&code, move |_, _, event, _| {
            if let brii::OtpEvent::Complete = event {
              note(&log, "complete");
            }
          })
          .detach();
          code
        })
        .clone();
      brii::PinInput::new("code", &code)
        .label("Verification code")
        .into_any_element()
    }
  });
  let code = slot.borrow().clone().expect("the field is drawn");

  let input = by_role(cx, Role::TextInput, "Verification code").expect("the label names the boxes");
  assert_eq!(input.description(), Some("4 digits"));
  click(cx, "boxes");
  assert!(
    by_role(cx, Role::TextInput, "Verification code")
      .is_some_and(|input| input.focused() == Some(true)),
    "a click focuses the named input"
  );
  keys(cx, "1 2 a 3");
  assert_eq!(
    cx.update(|_, cx| code.read(cx).value().clone()).as_ref(),
    "123",
    "only digits go in"
  );
  assert!(logged(&log).is_empty());
  keys(cx, "backspace 9 8");
  assert_eq!(
    cx.update(|_, cx| code.read(cx).value().clone()).as_ref(),
    "1298"
  );
  assert_eq!(logged(&log), ["complete"]);
  assert_eq!(
    by_role(cx, Role::TextInput, "Verification code")
      .and_then(|input| input.value().map(str::to_owned)),
    Some("1298".to_owned()),
    "assistive technology reads the code"
  );
}

#[gpui::test]
fn dismissing_a_portrait_video_card_does_not_play_the_video(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (play, dismiss) = (log.clone(), log.clone());
    div()
      .w(px(320.0))
      .child(
        brii::MediaCard::new("tour")
          .title("Take the tour")
          .media(
            brii::VideoThumbnail::new("video", "The tour")
              .length(90)
              .on_play(move |_, _| note(&play, "play")),
          )
          .portrait(true)
          .on_dismiss(move |_, _| note(&dismiss, "dismiss")),
      )
      .into_any_element()
  });

  let dismiss = by_role(cx, Role::Button, "Dismiss").expect("a close button");
  click_at(cx, &dismiss);
  assert_eq!(logged(&log), ["dismiss"]);
}

#[gpui::test]
fn a_masked_pin_input_takes_focus_from_tab_and_keeps_its_code_quiet(cx: &mut TestAppContext) {
  let slot = Rc::new(RefCell::new(None::<Entity<brii::OtpState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, window, cx| {
      let code = slot
        .borrow_mut()
        .get_or_insert_with(|| cx.new(|cx| brii::OtpState::new(4, window, cx).masked(true)))
        .clone();
      brii::PinInput::new("pin", &code)
        .label("PIN")
        .into_any_element()
    }
  });
  let code = slot.borrow().clone().expect("the field is drawn");

  keys(cx, "tab");
  let input = by_role(cx, Role::TextInput, "PIN").expect("a named input");
  assert_eq!(input.focused(), Some(true), "Tab reaches the boxes");
  keys(cx, "4 2");
  assert_eq!(
    cx.update(|_, cx| code.read(cx).value().clone()).as_ref(),
    "42"
  );
  let input = by_role(cx, Role::TextInput, "PIN").expect("a named input");
  assert_ne!(input.value(), Some("42"), "a masked code is not read out");
}

#[gpui::test]
fn the_wheel_scrolls_past_a_media_card_dismiss_button(cx: &mut TestAppContext) {
  let scroll = gpui::ScrollHandle::new();
  let (cx, _, _) = open(cx, {
    let scroll = scroll.clone();
    move |_, _, _| {
      div()
        .id("page")
        .w(px(320.0))
        .h(px(200.0))
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .child(
          brii::MediaCard::new("tour")
            .title("Take the tour")
            .media(brii::VideoThumbnail::new("video", "The tour").on_play(|_, _| {}))
            .portrait(true)
            .on_dismiss(|_, _| {}),
        )
        .child(div().h(px(800.0)))
        .into_any_element()
    }
  });

  let dismiss = by_role(cx, Role::Button, "Dismiss").expect("a close button");
  cx.simulate_event(gpui::ScrollEvent {
    position: dismiss.bounds().center(),
    delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-40.0))),
    ..Default::default()
  });
  draw(cx);
  assert!(
    scroll.offset().y < px(0.0),
    "the page scrolls under the pointer"
  );
}

#[gpui::test]
fn breadcrumbs_link_back_up_and_name_the_current_page(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (products, shoes) = (log.clone(), log.clone());
    brii::Breadcrumbs::new("path")
      .link("Products", move |_, _| note(&products, "products"))
      .link("Shoes", move |_, _| note(&shoes, "shoes"))
      .current("Trail runner")
      .into_any_element()
  });

  assert!(by_role(cx, Role::Navigation, "Breadcrumbs").is_some());
  let current = by_role(cx, Role::ListItem, "Trail runner").expect("the current page");
  assert_eq!(current.description(), Some("Current page"));
  click(cx, ("link", 1usize));
  assert_eq!(logged(&log), ["shoes"]);
}

#[gpui::test]
fn a_stepper_says_where_the_person_is_and_goes_back_only_to_steps_done(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let log = log.clone();
    div()
      .w(px(640.0))
      .child(
        brii::Stepper::new("checkout")
          .steps(["Cart", "Shipping", "Payment"])
          .current(1)
          .on_select(move |step, _, _| note(&log, format!("step {step}"))),
      )
      .into_any_element()
  });

  assert!(by_role(cx, Role::List, "Progress").is_some());
  let shipping = by_role(cx, Role::ListItem, "Shipping").expect("the current step");
  assert_eq!(shipping.description(), Some("step 2 of 3, current"));
  let payment = by_role(cx, Role::ListItem, "Payment").expect("a step ahead");
  assert_eq!(payment.description(), Some("step 3 of 3, not started"));
  assert!(
    by_role(cx, Role::Button, "Payment").is_none()
      && by_role(cx, Role::Button, "Shipping").is_none(),
    "only steps done can be gone back to"
  );
  let cart = by_role(cx, Role::Button, "Cart").expect("a step done");
  assert_eq!(cart.description(), Some("step 1 of 3, completed"));
  click_at(cx, &cart);
  assert_eq!(logged(&log), ["step 0"]);
}

#[gpui::test]
fn a_navigation_list_selects_places_and_opens_the_ones_under_them(cx: &mut TestAppContext) {
  use brii::{NavigationItem, NavigationList, NavigationSection};
  let selected = Rc::new(RefCell::new(gpui::SharedString::from("home")));
  let (cx, log, _) = open(cx, {
    let selected = selected.clone();
    move |log, _, cx| {
      let view = cx.entity();
      let (log, selected) = (log.clone(), selected.clone());
      div()
        .w(px(240.0))
        .child(
          NavigationList::new("main")
            .section(
              NavigationSection::new().items([
                NavigationItem::new("home", "Home").icon(brii::IconName::Inbox),
                NavigationItem::new("orders", "Orders")
                  .badge("12")
                  .children([NavigationItem::new("drafts", "Drafts")]),
                NavigationItem::new("reports", "Reports").disabled(true),
              ]),
            )
            .section(
              NavigationSection::new()
                .title("Sales channels")
                .items([NavigationItem::new("store", "Online store")]),
            )
            .selected(selected.borrow().clone())
            .on_select({
              let selected = selected.clone();
              move |value, _, cx| {
                note(&log, value.to_string());
                *selected.borrow_mut() = value.clone();
                view.update(cx, |_, cx| cx.notify());
              }
            }),
        )
        .into_any_element()
    }
  });

  assert!(by_role(cx, Role::Navigation, "Main").is_some());
  assert!(by_role(cx, Role::Heading, "Sales channels").is_some());
  assert_eq!(
    by_role(cx, Role::Button, "Home").and_then(|home| home.selected()),
    Some(true)
  );
  assert!(
    by_role(cx, Role::Button, "Drafts").is_none(),
    "closed until Orders is picked"
  );
  let orders = by_role(cx, Role::Button, "Orders").expect("a place");
  click_at(cx, &orders);
  let drafts = by_role(cx, Role::Button, "Drafts").expect("open under Orders");
  click_at(cx, &drafts);
  assert!(
    by_role(cx, Role::Button, "Drafts").is_some(),
    "stays open while a child is picked"
  );
  let reports = by_role(cx, Role::Button, "Reports").expect("a disabled place");
  click_at(cx, &reports);
  assert_eq!(logged(&log), ["orders", "drafts"]);
}

#[gpui::test]
fn a_tree_opens_folders_and_moves_with_the_keyboard(cx: &mut TestAppContext) {
  use brii::{TreeItem, TreeState};
  let slot = Rc::new(RefCell::new(None::<Entity<TreeState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, _, cx| {
      let files = slot
        .borrow_mut()
        .get_or_insert_with(|| {
          cx.new(|cx| {
            TreeState::new(cx).items([
              TreeItem::new("src", "src").children([
                TreeItem::new("src/lib.rs", "lib.rs"),
                TreeItem::new("src/main.rs", "main.rs"),
              ]),
              TreeItem::new("README.md", "README.md"),
            ])
          })
        })
        .clone();
      brii::Tree::new(&files)
        .w(px(240.0))
        .h(px(200.0))
        .into_any_element()
    }
  });
  let files = slot.borrow().clone().expect("the tree is drawn");

  let src = by_role(cx, Role::TreeItem, "src").expect("a folder");
  assert!(
    by_role(cx, Role::TreeItem, "lib.rs").is_none(),
    "folders start closed"
  );
  click_at(cx, &src);
  assert!(
    by_role(cx, Role::TreeItem, "lib.rs").is_some(),
    "a click opens a folder"
  );
  keys(cx, "down");
  assert_eq!(
    cx.update(|_, cx| files.read(cx).selected_item().map(|item| item.id.clone())),
    Some("src/lib.rs".into())
  );
  keys(cx, "up left");
  assert!(
    by_role(cx, Role::TreeItem, "lib.rs").is_none(),
    "Left closes the folder"
  );
}

#[gpui::test]
fn tab_reaches_a_named_tree_and_the_arrows_move_in_it(cx: &mut TestAppContext) {
  use brii::{TreeItem, TreeState};
  use gpui::Focusable as _;
  let slot = Rc::new(RefCell::new(None::<Entity<TreeState>>));
  let (cx, _, _) = open(cx, {
    let slot = slot.clone();
    move |_, _, cx| {
      let files = slot
        .borrow_mut()
        .get_or_insert_with(|| {
          cx.new(|cx| {
            TreeState::new(cx).items([TreeItem::new("a", "a.rs"), TreeItem::new("b", "b.rs")])
          })
        })
        .clone();
      div()
        .flex()
        .flex_col()
        .child(Button::new("before", "Before"))
        .child(
          brii::Tree::new(&files)
            .label("Files")
            .w(px(240.0))
            .h(px(120.0)),
        )
        .into_any_element()
    }
  });
  let files = slot.borrow().clone().expect("the tree is drawn");

  keys(cx, "tab tab");
  assert!(
    cx.update(|window, cx| files.read(cx).focus_handle(cx).is_focused(window)),
    "Tab lands on the tree"
  );
  keys(cx, "down down");
  assert_eq!(
    cx.update(|_, cx| files.read(cx).selected_item().map(|item| item.id.clone())),
    Some("b".into())
  );
  assert!(
    by_role(cx, Role::Group, "Files").is_some(),
    "the label names the tree"
  );
}

#[gpui::test]
fn a_navigation_list_opens_every_level_above_the_selected_place(cx: &mut TestAppContext) {
  use brii::{NavigationItem, NavigationList, NavigationSection};
  let (cx, _, _) = open(cx, |_, _, _| {
    NavigationList::new("main")
      .section(
        NavigationSection::new().items([NavigationItem::new("orders", "Orders")
          .children([NavigationItem::new("drafts", "Drafts")
            .children([NavigationItem::new("old", "Old drafts")])])]),
      )
      .selected("old")
      .into_any_element()
  });

  assert!(by_role(cx, Role::Button, "Drafts").is_some());
  assert_eq!(
    by_role(cx, Role::Button, "Old drafts").and_then(|old| old.selected()),
    Some(true),
    "a place two levels down shows, selected"
  );
}

#[gpui::test]
fn a_stepper_stays_inside_a_narrow_container(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .w(px(320.0))
      .child(
        brii::Stepper::new("checkout")
          .steps([
            "Shopping cart",
            "Shipping address",
            "Payment method",
            "Review the order",
          ])
          .current(1),
      )
      .into_any_element()
  });

  let last = by_role(cx, Role::ListItem, "Review the order").expect("the last step");
  assert!(
    last.bounds().right() <= px(320.0),
    "the last step ends at {:?}, past the container",
    last.bounds().right()
  );
}

#[gpui::test]
fn a_navigation_row_says_its_badge_and_any_value_is_a_safe_id(cx: &mut TestAppContext) {
  use brii::{NavigationItem, NavigationList, NavigationSection};
  let (cx, _, _) = open(cx, |_, _, _| {
    NavigationList::new("main")
      .section(NavigationSection::new().title("Settings").items([
        NavigationItem::new("orders", "Orders").badge("12"),
        NavigationItem::new("title", "Title"),
      ]))
      .into_any_element()
  });

  assert_eq!(
    by_role(cx, Role::Button, "Orders").and_then(|orders| orders.description().map(str::to_owned)),
    Some("12".to_owned()),
    "assistive technology hears the badge"
  );
  assert!(by_role(cx, Role::Heading, "Settings").is_some());
  assert!(by_role(cx, Role::Button, "Title").is_some());
}

fn open_alert(cx: &mut TestAppContext) -> (&mut VisualTestContext, Log) {
  let open_now = Rc::new(Cell::new(false));
  let (cx, log, _) = open(cx, move |log, _, cx| {
    let view = cx.entity();
    let (opener, confirmer, canceller) = (open_now.clone(), open_now.clone(), open_now.clone());
    let (confirmed, cancelled) = (log.clone(), log.clone());
    let (view_confirm, view_cancel) = (view.clone(), view.clone());
    div()
      .size_full()
      .child(Button::new("show", "Delete…").on_click(move |_, _, cx| {
        opener.set(true);
        view.update(cx, |_, cx| cx.notify());
      }))
      .child(
        brii::AlertDialog::new("delete")
          .open(open_now.get())
          .title("Delete 3 products?")
          .description("This can't be undone.")
          .confirm("Delete", move |_, cx| {
            note(&confirmed, "delete");
            confirmer.set(false);
            view_confirm.update(cx, |_, cx| cx.notify());
          })
          .on_cancel(move |_, cx| {
            note(&cancelled, "cancel");
            canceller.set(false);
            view_cancel.update(cx, |_, cx| cx.notify());
          }),
      )
      .into_any_element()
  });
  (cx, log)
}

fn alert_shown(cx: &mut VisualTestContext) -> bool {
  by_role(cx, Role::AlertDialog, "Delete 3 products?").is_some_and(|alert| alert.visible())
}

#[gpui::test]
fn an_alert_dialog_waits_for_an_answer_and_reaches_cancel_first(cx: &mut TestAppContext) {
  let (cx, log) = open_alert(cx);

  click(cx, "show");
  assert!(alert_shown(cx), "it opens");
  let alert = by_role(cx, Role::AlertDialog, "Delete 3 products?").expect("an alert dialog");
  assert_eq!(alert.description(), Some("This can't be undone."));

  press(cx, "enter");
  cx.simulate_click(point(px(4.0), px(4.0)), Modifiers::default());
  draw(cx);
  assert!(
    logged(&log).is_empty(),
    "neither Enter nor the backdrop answers it"
  );
  assert!(alert_shown(cx));

  keys(cx, "tab");
  assert_eq!(
    element(cx, "cancel").focused(),
    Some(true),
    "Tab reaches Cancel first"
  );
  keys(cx, "escape");
  draw(cx);
  assert_eq!(logged(&log), ["cancel"]);
  assert!(!alert_shown(cx));
  assert_eq!(element(cx, "show").focused(), Some(true), "focus goes back");

  click(cx, "show");
  click(cx, "confirm");
  assert_eq!(logged(&log), ["cancel", "delete"]);
}

#[gpui::test]
fn a_hover_card_opens_after_the_pointer_rests_and_closes_after_it_leaves(cx: &mut TestAppContext) {
  let (cx, _, _) = open(cx, |_, _, _| {
    div()
      .pt(px(200.0))
      .pl(px(100.0))
      .child(
        brii::HoverCard::new("ada", Link::new("ada-link", "Ada Lovelace"))
          .child(brii::paragraph("Wrote the first program.")),
      )
      .into_any_element()
  });

  let link = element(cx, "ada-link");
  cx.simulate_mouse_move(link.bounds().center(), None, Modifiers::default());
  cx.executor().advance_clock(Duration::from_millis(100));
  draw(cx);
  assert!(!shown(cx, "brii-hover-card"), "not on a passing pointer");
  cx.executor().advance_clock(Duration::from_secs(1));
  draw(cx);
  assert!(
    shown(cx, "brii-hover-card"),
    "the card opens once the pointer rests"
  );
  assert!(text_shown(cx, "Wrote the first program."));

  cx.simulate_mouse_move(point(px(4.0), px(4.0)), None, Modifiers::default());
  cx.executor().advance_clock(Duration::from_secs(1));
  draw(cx);
  assert!(
    !shown(cx, "brii-hover-card"),
    "it closes after the pointer leaves"
  );
}

fn right_click(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>) {
  cx.simulate_event(gpui::MouseDownEvent {
    button: gpui::MouseButton::Right,
    position: at,
    click_count: 1,
    ..Default::default()
  });
  cx.simulate_event(gpui::MouseUpEvent {
    button: gpui::MouseButton::Right,
    position: at,
    click_count: 1,
    ..Default::default()
  });
  draw(cx);
}

fn open_context_menu(cx: &mut TestAppContext) -> (&mut VisualTestContext, Log) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (rename, delete) = (log.clone(), log.clone());
    div()
      .p(px(40.0))
      .child(
        brii::ContextMenu::new(
          "file-menu",
          div()
            .w(px(200.0))
            .h(px(40.0))
            .child(Button::new("file", "notes.txt")),
        )
        .items([
          brii::MenuItem::action("Rename", move |_, _| note(&rename, "rename")),
          brii::MenuItem::separator(),
          brii::MenuItem::action("Delete", move |_, _| note(&delete, "delete"))
            .tone(brii::Tone::Critical),
        ]),
      )
      .into_any_element()
  });
  (cx, log)
}

fn context_menu_shown(cx: &mut VisualTestContext) -> bool {
  draw(cx);
  cx.update(|window, _| {
    snapshots(window)
      .into_iter()
      .any(|node| node.role() == Some(Role::MenuItem) && node.label() == Some("Rename"))
  })
}

#[gpui::test]
fn a_context_menu_opens_at_the_pointer_and_runs_the_picked_action(cx: &mut TestAppContext) {
  let (cx, log) = open_context_menu(cx);

  assert!(!context_menu_shown(cx));
  let file = element(cx, "file");
  right_click(cx, file.bounds().center());
  assert!(context_menu_shown(cx), "a right click opens it");
  let rename = by_role(cx, Role::MenuItem, "Rename").expect("an action");
  assert_eq!(rename.focused(), Some(true), "the first action takes focus");
  assert!(
    (rename.bounds().origin.y - file.bounds().center().y).abs() < px(24.0),
    "it opens at the pointer"
  );
  keys(cx, "down");
  assert_eq!(
    by_role(cx, Role::MenuItem, "Delete").and_then(|delete| delete.focused()),
    Some(true),
    "Down skips the separator"
  );
  press(cx, "enter");
  assert_eq!(logged(&log), ["delete"]);
  assert!(!context_menu_shown(cx), "picking closes it");
}

#[gpui::test]
fn a_context_menu_opens_from_the_keyboard_and_escape_gives_focus_back(cx: &mut TestAppContext) {
  let (cx, log) = open_context_menu(cx);

  keys(cx, "tab");
  assert_eq!(element(cx, "file").focused(), Some(true));
  keys(cx, "shift-f10");
  assert!(context_menu_shown(cx), "Shift-F10 opens it");
  keys(cx, "escape");
  assert!(!context_menu_shown(cx));
  assert_eq!(element(cx, "file").focused(), Some(true), "focus goes back");

  let file = element(cx, "file");
  right_click(cx, file.bounds().center());
  cx.simulate_click(point(px(4.0), px(300.0)), Modifiers::default());
  draw(cx);
  assert!(!context_menu_shown(cx), "a press outside closes it");
  assert!(logged(&log).is_empty());
}

#[gpui::test]
fn a_context_menu_in_a_modal_shows_over_it_and_escape_closes_only_the_menu(
  cx: &mut TestAppContext,
) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let (rename, closed) = (log.clone(), log.clone());
    let actions = (0..30).map(|ix| brii::MenuItem::action(format!("Action {ix}"), |_, _| {}));
    brii::Modal::new("files")
      .open(true)
      .title("Files")
      .child(
        brii::ContextMenu::new("file-menu", Button::new("file", "notes.txt")).items(
          std::iter::once(brii::MenuItem::action("Rename", move |_, _| {
            note(&rename, "rename")
          }))
          .chain(actions),
        ),
      )
      .on_close(move |_, _| note(&closed, "close modal"))
      .into_any_element()
  });

  let file = element(cx, "file");
  right_click(cx, file.bounds().center());
  assert!(context_menu_shown(cx));
  keys(cx, "escape");
  assert!(!context_menu_shown(cx), "Escape closes the menu");
  assert!(logged(&log).is_empty(), "and leaves the modal open");

  // Reopened after it was scrolled, it starts on its first action, in view.
  right_click(cx, file.bounds().center());
  keys(cx, "end");
  keys(cx, "escape");
  right_click(cx, file.bounds().center());
  let rename = by_role(cx, Role::MenuItem, "Rename").expect("the first action");
  assert_eq!(rename.focused(), Some(true));
  assert!(
    (rename.bounds().origin.y - file.bounds().center().y).abs() < px(24.0),
    "the first action is in view, at the pointer, not scrolled away"
  );
  click_at(cx, &rename);
  assert_eq!(
    logged(&log),
    ["rename"],
    "the menu is over the modal, so the click reaches it"
  );
}

#[gpui::test]
fn opening_an_open_context_menu_again_still_gives_focus_back_to_the_target(
  cx: &mut TestAppContext,
) {
  let (cx, _) = open_context_menu(cx);

  keys(cx, "tab");
  keys(cx, "shift-f10");
  keys(cx, "shift-f10");
  assert!(context_menu_shown(cx));
  keys(cx, "escape");
  assert!(!context_menu_shown(cx));
  assert_eq!(
    element(cx, "file").focused(),
    Some(true),
    "focus goes back to the target"
  );

  let file = element(cx, "file");
  right_click(cx, file.bounds().center());
  right_click(cx, file.bounds().center());
  keys(cx, "escape");
  assert_eq!(
    element(cx, "file").focused(),
    Some(true),
    "also after two right clicks"
  );
}

#[gpui::test]
fn a_context_menu_in_a_popover_keeps_the_popover_open_when_picked(cx: &mut TestAppContext) {
  let (cx, log, _) = open(cx, |log, _, _| {
    let pick = log.clone();
    let actions = (0..6).map(|ix| brii::MenuItem::action(format!("Action {ix}"), |_, _| {}));
    div()
      .p(px(40.0))
      .child(
        brii::Popover::new("panel", Button::new("open-panel", "Open")).child(
          brii::ContextMenu::new("file-menu", Button::new("file", "notes.txt")).items(
            actions.chain(std::iter::once(brii::MenuItem::action(
              "Last",
              move |_, _| note(&pick, "last"),
            ))),
          ),
        ),
      )
      .into_any_element()
  });

  click(cx, "open-panel");
  let file = element(cx, "file");
  right_click(cx, file.bounds().center());
  let last = by_role(cx, Role::MenuItem, "Last").expect("an action below the panel");
  assert!(
    last.bounds().origin.y > file.bounds().bottom() + px(60.0),
    "it lies outside the panel"
  );
  click_at(cx, &last);
  assert_eq!(logged(&log), ["last"]);
  assert!(shown(cx, "file"), "the popover stays open");

  right_click(cx, file.bounds().center());
  cx.simulate_click(point(px(4.0), px(500.0)), Modifiers::default());
  draw(cx);
  assert!(
    !context_menu_shown_named(cx, "Last"),
    "a press outside both closes the menu"
  );
  assert!(!shown(cx, "file"), "and the popover");
}

fn context_menu_shown_named(cx: &mut VisualTestContext, label: &str) -> bool {
  by_role(cx, Role::MenuItem, label).is_some()
}
