//! The components, one module each.

mod badge;
pub(crate) mod button;
pub(crate) mod checkbox;
mod divider;
pub(crate) mod focus;
mod frame;
mod kbd;
mod link;
mod menu;
mod popup_list;
mod select;
mod slider;
mod stack;
mod switch;
mod text;
mod text_field;
pub(crate) mod tooltip;

pub use badge::{Badge, badge};
pub use button::{Button, ButtonVariant};
pub use checkbox::Checkbox;
pub use divider::{Divider, divider};
pub use frame::{Background, Border, Frame, frame};
pub use kbd::{Kbd, kbd};
pub use link::Link;
pub use menu::{Menu, MenuItem};
pub use select::{Select, SelectOption};
pub use slider::Slider;
pub use stack::{Align, Direction, Justify, Stack, hstack, stack};
pub use switch::Switch;
pub use text::{
  Heading, HeadingLevel, Paragraph, Text, TextColor, TextWeight, heading, paragraph, text,
};
pub use text_field::TextField;
pub use tooltip::{Tooltip, tooltip};
