//! The components, one module each.

mod avatar;
mod badge;
mod banner;
pub(crate) mod button;
mod card;
pub(crate) mod checkbox;
mod divider;
pub(crate) mod focus;
mod frame;
mod kbd;
mod link;
mod menu;
mod modal;
mod pagination;
mod popup_list;
mod progress_bar;
mod radio_group;
mod select;
mod slider;
mod spinner;
mod stack;
mod switch;
mod tabs;
mod tag;
mod text;
mod text_field;
pub(crate) mod toast;
pub(crate) mod tooltip;

pub use avatar::{Avatar, AvatarSize};
pub use badge::{Badge, badge};
pub use banner::Banner;
pub use button::{Button, ButtonVariant};
pub use card::{Card, card};
pub use checkbox::Checkbox;
pub use divider::{Divider, divider};
pub use frame::{Background, Border, Frame, frame};
pub use kbd::{Kbd, kbd};
pub use link::Link;
pub use menu::{Menu, MenuItem};
pub use modal::{Modal, ModalSize};
pub use pagination::Pagination;
pub use progress_bar::{ProgressBar, ProgressSize};
pub use radio_group::{RadioGroup, RadioOption};
pub use select::{Select, SelectOption};
pub use slider::Slider;
pub use spinner::Spinner;
pub use stack::{Align, Direction, Justify, Stack, hstack, stack};
pub use switch::Switch;
pub use tabs::{TabItem, Tabs};
pub use tag::Tag;
pub use text::{
  Heading, HeadingLevel, Paragraph, Text, TextColor, TextWeight, heading, paragraph, text,
};
pub use text_field::TextField;
pub use toast::{Toast, toast};
pub use tooltip::{Tooltip, tooltip};
