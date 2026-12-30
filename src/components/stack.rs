//! Stack: children in a row or a column, with a gap between them.

use gpui::{AnyElement, App, IntoElement, RenderOnce, StyleRefinement, Window, div, prelude::*};

use crate::macros::apply_style;
use crate::tokens::Space;

/// Which way a stack lays out its children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
  /// Top to bottom.
  #[default]
  Block,
  /// Start to end, in a row.
  Inline,
}

/// Where children sit across the stack's direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
  /// As wide (or tall) as the stack.
  #[default]
  Stretch,
  Start,
  Center,
  End,
  /// On the first line of text, for a row of controls and labels.
  Baseline,
}

/// How children share the room along the stack's direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Justify {
  #[default]
  Start,
  Center,
  End,
  /// The first at the start, the last at the end, the rest evenly between.
  SpaceBetween,
}

/// Children in a row or a column, `gap` apart. A stack adds no padding of its own.
#[derive(IntoElement)]
pub struct Stack {
  direction: Direction,
  gap: Space,
  align: Align,
  justify: Justify,
  wrap: bool,
  style: StyleRefinement,
  children: Vec<AnyElement>,
}

container!(Stack);

/// A [`Stack`] that lays its children out top to bottom.
pub fn stack() -> Stack {
  Stack {
    direction: Direction::Block,
    gap: Space::None,
    align: Align::Stretch,
    justify: Justify::Start,
    wrap: false,
    style: StyleRefinement::default(),
    children: Vec::new(),
  }
}

/// A [`Stack`] that lays its children out in a row, centered across it.
pub fn hstack() -> Stack {
  stack().direction(Direction::Inline).align(Align::Center)
}

impl Stack {
  pub fn direction(mut self, direction: Direction) -> Self {
    self.direction = direction;
    self
  }

  pub fn gap(mut self, gap: Space) -> Self {
    self.gap = gap;
    self
  }

  pub fn align(mut self, align: Align) -> Self {
    self.align = align;
    self
  }

  pub fn justify(mut self, justify: Justify) -> Self {
    self.justify = justify;
    self
  }

  /// Lets children that don't fit move to a new line.
  pub fn wrap(mut self, wrap: bool) -> Self {
    self.wrap = wrap;
    self
  }
}

impl RenderOnce for Stack {
  fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let element = div()
      .flex()
      .gap(self.gap.px())
      .map(|this| match self.direction {
        Direction::Block => this.flex_col(),
        Direction::Inline => this.flex_row(),
      })
      .map(|this| match self.align {
        Align::Stretch => this,
        Align::Start => this.items_start(),
        Align::Center => this.items_center(),
        Align::End => this.items_end(),
        Align::Baseline => this.items_baseline(),
      })
      .map(|this| match self.justify {
        Justify::Start => this.justify_start(),
        Justify::Center => this.justify_center(),
        Justify::End => this.justify_end(),
        Justify::SpaceBetween => this.justify_between(),
      })
      .when(self.wrap, |this| this.flex_wrap());
    apply_style(element, &self.style).children(self.children)
  }
}
