//! brii: a design system for GPUI apps.
//!
//! The behavior of every control (focus, keyboard, accessibility, state) comes from `gpui-base`;
//! brii adds the tokens, the look and a declarative API. The component set and the shape of that
//! API (`tone`, `variant`, a named spacing scale) are modeled on the ideas of Shopify's Polaris,
//! with no code, assets or token values taken from it. The look, colors and measures are brii's
//! own.
//!
//! Call [`init`] once, before the first window opens, then build screens from the components:
//!
//! ```ignore
//! brii::init(brii::Theme::dark(), cx);
//!
//! stack()
//!   .gap(Space::Base)
//!   .child(heading("Settings"))
//!   .child(Button::new("save", "Save").variant(ButtonVariant::Primary))
//! ```

#[macro_use]
mod macros;

pub mod components;
pub mod theme;
pub mod tokens;

pub use components::*;
pub use theme::{Appearance, Palette, Theme, ToneColors, init};
pub use tokens::{ControlSize, Radius, Space, TextSize, Tone};
