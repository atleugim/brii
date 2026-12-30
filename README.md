# brii

A design system for [GPUI](https://www.gpui.rs) apps, built on
[gpui-base](https://gpui-kit.com/base/). *Brii* means "beauty" in Dovahzul.

gpui-base supplies the behavior of every control: focus, keyboard, accessibility and state. brii
adds the tokens, the look and a declarative API. The component set and the shape of that API
(`tone`, `variant`, a named spacing scale) are modeled on the ideas of Shopify's Polaris, with no
code, assets or token values taken from it.

## Use

```toml
[dependencies]
brii = { git = "https://github.com/atleugim/brii" }
gpui = "0.3.0"
```

```rust
use brii::{Button, ButtonVariant, Space, Theme, heading, stack};

// Once, before the first window opens.
brii::init(Theme::dark(), cx);

// In a view's render.
stack()
  .gap(Space::Base)
  .child(heading("Settings"))
  .child(Button::new("save", "Save").variant(ButtonVariant::Primary))
```

## Components

| Group | Components |
|---|---|
| Layout | `Frame`, `Stack`, `Divider` |
| Typography | `Text`, `Paragraph`, `Heading` |
| Actions | `Button` |
| Feedback | `Badge` |

## Gallery

Every component on one screen:

```sh
cargo run --example gallery
BRII_THEME=light cargo run --example gallery
```

## License

[MIT](LICENSE).
