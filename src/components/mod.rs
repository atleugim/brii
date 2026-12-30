//! The components, one module each.

mod badge;
mod button;
mod divider;
mod frame;
mod stack;
mod text;

pub use badge::{Badge, badge};
pub use button::{Button, ButtonVariant};
pub use divider::{Divider, divider};
pub use frame::{Background, Border, Frame, frame};
pub use stack::{Align, Direction, Justify, Stack, hstack, stack};
pub use text::{
  Heading, HeadingLevel, Paragraph, Text, TextColor, TextWeight, heading, paragraph, text,
};
