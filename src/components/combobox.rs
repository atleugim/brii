//! Combobox: a text field that suggests options as the person types, and picks one.

use std::rc::Rc;

use gpui::{
  App, Entity, Focusable as _, FontWeight, IntoElement, KeyDownEvent, MouseButton, RenderOnce,
  Role, ScrollHandle, SharedString, Window, anchored, deferred, div, prelude::*, px,
};
use gpui_base::TestSupportExt as _;
use gpui_base::input::{Input, InputAccessibility, InputState};

use crate::components::focus::{DISABLED_OPACITY, focus_ring};
use crate::components::select::SelectOption;
use crate::components::text::readable_once;
use crate::theme::Theme;
use crate::tokens::{ControlSize, Radius, Space, TextSize};

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type PickHandler = Rc<dyn Fn(&SelectOption, &mut Window, &mut App)>;

/// A text field around an [`InputState`] the caller owns, with the options whose label holds what
/// is typed in a list under it. Up and Down move through the list, Enter picks the option, and
/// Escape closes the list; a press on an option picks it too. Picking puts the option's label in
/// the field and calls [`Combobox::on_select`] with its value.
///
/// ```ignore
/// Combobox::new(&self.country).label("Country")
///   .options([SelectOption::new("mx", "Mexico"), SelectOption::new("ca", "Canada")])
///   .on_select(cx.listener(|this, value, _, cx| { this.country_code = value.clone(); cx.notify() }))
/// ```
#[derive(IntoElement)]
pub struct Combobox {
  state: Entity<InputState>,
  label: Option<SharedString>,
  options: Vec<SelectOption>,
  disabled: bool,
  on_select: Option<SelectHandler>,
}

impl Combobox {
  pub fn new(state: &Entity<InputState>) -> Self {
    Self {
      state: state.clone(),
      label: None,
      options: Vec::new(),
      disabled: false,
      on_select: None,
    }
  }

  pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    self.label = Some(label.into());
    self
  }

  pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
    self.options.extend(options);
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  pub fn on_select(
    mut self,
    on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
  ) -> Self {
    self.on_select = Some(Rc::new(on_select));
    self
  }
}

/// The options whose label holds `query`, ignoring case, in their order.
pub(crate) fn matching<'a>(options: &'a [SelectOption], query: &str) -> Vec<&'a SelectOption> {
  let query = query.trim().to_lowercase();
  options
    .iter()
    .filter(|option| option.label.to_lowercase().contains(&query))
    .collect()
}

/// What the list keeps between frames: the highlighted row, the text it was closed on, so it
/// stays closed until the text changes, and its scroll position.
#[derive(Default)]
struct ListState {
  active: usize,
  closed_on: Option<SharedString>,
  scroll: ScrollHandle,
}

impl RenderOnce for Combobox {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let palette = *Theme::palette(cx);
    let size = ControlSize::Base;
    let state = self.state;
    let disabled = self.disabled;
    let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
    let list = window.use_keyed_state(("brii-combobox", state.entity_id()), cx, |_, _| {
      ListState::default()
    });
    let query = state.read(cx).value();
    let matches: Vec<SelectOption> = matching(&self.options, &query)
      .into_iter()
      .cloned()
      .collect();
    // Once the text moves off what the list was closed on, the list may open again, even back on
    // that same text.
    if list
      .read(cx)
      .closed_on
      .as_ref()
      .is_some_and(|closed_on| *closed_on != query)
    {
      list.update(cx, |list, _| list.closed_on = None);
    }
    let closed = list.read(cx).closed_on.as_ref() == Some(&query);
    let scroll = list.read(cx).scroll.clone();
    let open = focused && !matches.is_empty() && !closed;
    let active = list.read(cx).active.min(matches.len().saturating_sub(1));

    let accessibility = InputAccessibility::new(Some(Role::ComboBox))
      .with_label(self.label.clone())
      .with_value_exposed(true)
      .with_expanded(Some(open));
    state.update(cx, |state, cx| {
      state.set_disabled(disabled, cx);
      state.set_accessibility(accessibility);
    });

    let pick: PickHandler = {
      let (state, list, on_select) = (state.clone(), list.clone(), self.on_select.clone());
      Rc::new(move |option, window, cx| {
        let label = option.label.clone();
        list.update(cx, |list, _| {
          list.closed_on = Some(label.clone());
          list.active = 0;
          list.scroll.scroll_to_item(0);
        });
        state.update(cx, |state, cx| state.set_value(label, window, cx));
        if let Some(on_select) = &on_select {
          on_select(&option.value, window, cx);
        }
      })
    };

    let keys = {
      let (list, pick, matches, query) =
        (list.clone(), pick.clone(), matches.clone(), query.clone());
      move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
        if !open {
          if event.keystroke.key == "down" && !matches.is_empty() {
            list.update(cx, |list, cx| {
              list.closed_on = None;
              cx.notify();
            });
            cx.stop_propagation();
          }
          return;
        }
        let highlight = |list: &Entity<ListState>, ix: usize, cx: &mut App| {
          list.update(cx, |list, cx| {
            list.active = ix;
            list.scroll.scroll_to_item(ix);
            cx.notify();
          })
        };
        match event.keystroke.key.as_str() {
          "down" => highlight(&list, (active + 1) % matches.len(), cx),
          "up" => highlight(&list, (active + matches.len() - 1) % matches.len(), cx),
          "enter" => pick(&matches[active], window, cx),
          "escape" => list.update(cx, |list, cx| {
            list.closed_on = Some(query.clone());
            cx.notify();
          }),
          _ => return,
        }
        cx.stop_propagation();
      }
    };

    let border = if focused {
      palette.focus_ring
    } else {
      palette.border_strong
    };
    let field = gpui_base::InputBase::new(("brii-combobox-field", state.entity_id()))
      .semantic_owner(state.entity_id())
      .focused(focused)
      .disabled(disabled)
      .flex()
      .items_center()
      .h(size.height())
      .px(size.padding_x())
      .rounded(size.radius().px())
      .border_1()
      .border_color(border)
      .bg(palette.surface_input)
      .text_color(palette.text)
      .text_size(size.text().px())
      .when(focused, |this| {
        this.shadow(vec![focus_ring(border.opacity(0.25))])
      })
      .when(disabled, |this| this.opacity(DISABLED_OPACITY))
      .child(div().flex_1().min_w_0().child(Input::new(&state)));

    let popup = open.then(|| {
      let rows = matches.iter().enumerate().map(|(ix, option)| {
        let pick = pick.clone();
        let option_for_click = option.clone();
        let hover = palette.surface_hover;
        div()
          .id(("option", ix))
          .test_support()
          .role(Role::ListBoxOption)
          .aria_label(option.label.clone())
          .aria_selected(ix == active)
          .px(Space::Small200.px())
          .py(Space::Small400.px())
          .rounded(Radius::Base.px())
          .when(ix == active, |this| this.bg(palette.surface_active))
          .hover(move |style| style.bg(hover))
          .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
            pick(&option_for_click, window, cx);
          })
          .child(readable_once("label", option.label.clone()))
      });
      deferred(
        anchored().snap_to_window().child(
          div()
            .id("options")
            .test_support()
            .role(Role::ListBox)
            .occlude()
            .min_w(px(200.0))
            .max_h(px(240.0))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .flex()
            .flex_col()
            .p(Space::Small400.px())
            .mt(Space::Small400.px())
            .rounded(Radius::Large.px())
            .border_1()
            .border_color(palette.border)
            .bg(palette.surface)
            .text_size(TextSize::Base.px())
            .text_color(palette.text)
            .shadow(vec![gpui::BoxShadow {
              color: gpui::black().opacity(0.16),
              offset: gpui::point(px(0.0), px(6.0)),
              blur_radius: px(18.0),
              spread_radius: px(-4.0),
              inset: false,
            }])
            .children(rows),
        ),
      )
      .priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY))
    });

    div()
      .id(("brii-combobox-root", state.entity_id()))
      .flex()
      .flex_col()
      .gap(Space::Small400.px())
      .capture_key_down(keys)
      // Escape in a modal or a sheet arrives as their Cancel: with the list open, it closes only
      // the list.
      .when(open, |this| {
        let (list, query) = (list.clone(), query.clone());
        this.on_action(move |_: &gpui_base::actions::Cancel, _, cx| {
          list.update(cx, |list, cx| {
            list.closed_on = Some(query.clone());
            cx.notify();
          });
        })
      })
      .when_some(self.label, |this, label| {
        this.child(
          div()
            .text_size(TextSize::Base.px())
            .line_height(TextSize::Base.line_height())
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.text)
            .child(readable_once("label", label)),
        )
      })
      .child(field)
      // At the bottom edge of the field, so the anchored panel opens under it.
      .child(div().relative().h_0().children(popup))
  }
}

#[cfg(test)]
mod tests {
  use super::{SelectOption, matching};

  #[test]
  fn matching_keeps_the_options_that_hold_the_text() {
    let options = [
      SelectOption::new("mx", "Mexico"),
      SelectOption::new("ca", "Canada"),
      SelectOption::new("ma", "Morocco"),
    ];
    let labels = |query| -> Vec<&str> {
      matching(&options, query)
        .iter()
        .map(|option| option.label.as_ref())
        .collect()
    };
    assert_eq!(labels("CO"), ["Mexico", "Morocco"]);
    assert_eq!(labels(" "), ["Mexico", "Canada", "Morocco"]);
    assert!(labels("peru").is_empty());
  }
}
