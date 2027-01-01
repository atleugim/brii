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
gpui-base = "1.2.0"
gpui_platform = { version = "0.3.0", features = ["font-kit"] }
```

Serve brii's icons, call `brii::init` once before the first window, and open each window on
gpui-base's `Root`, which moves focus with Tab and hosts menus and other popups:

```rust
use brii::{Button, ButtonVariant, Space, Theme, heading, stack};

gpui_platform::application()
  .with_assets(brii::Assets)
  .run(|cx| {
    brii::init(Theme::dark(), cx);
    let opened = cx.open_window(Default::default(), |window, cx| {
      let view = cx.new(|cx| MyView::new(window, cx));
      cx.new(|cx| gpui_base::Root::new(view, window, cx))
    });
    cx.spawn(async move |_| opened.await.expect("the window opens")).detach();
  });

// In a view's render.
stack()
  .gap(Space::Base)
  .child(heading("Settings"))
  .child(Button::new("save", "Save").variant(ButtonVariant::Primary))
```

An app with its own asset source serves brii's icons by calling `brii::icons::load(path)` from it.
Switch themes at any time with `brii::set_theme`.

## Components

| Group | Components |
|---|---|
| Layout | `Page`, `Layout`, `Frame`, `Stack`, `Divider`, `Card`, `Collapsible` |
| Typography | `Text`, `Paragraph`, `Heading`, `List`, `DescriptionList` |
| Actions | `Button`, `ButtonGroup`, `Link`, `Menu` |
| Forms | `TextField`, `TextArea`, `NumberField`, `TimeField`, `PinInput`, `Combobox`, `DatePicker`, `ColorPicker`, `Checkbox`, `RadioGroup`, `Switch`, `Select`, `Slider`, `RangeSlider`, `DropZone` |
| Data | `DataTable`, `IndexTable`, `ResourceList`, `Filters` |
| Navigation | `Tabs`, `Pagination`, `Breadcrumbs`, `Stepper`, `NavigationList`, `Tree` |
| Overlays | `Modal`, `AlertDialog`, `Sheet`, `Popover`, `Menu`, `ContextMenu`, `HoverCard`, `Tooltip` |
| Feedback | `Badge`, `Banner`, `Toast`, `InlineError`, `ProgressBar`, `Spinner`, `Skeleton`, `EmptyState` |
| Media | `Icon`, `Kbd`, `Avatar`, `Thumbnail`, `VideoThumbnail`, `MediaCard`, `Tag` |

### Against Polaris

Some Polaris components are here under another name or are covered by one that is:

| Polaris | In brii |
|---|---|
| `ChoiceList`, `RadioButton` | `RadioGroup` |
| `Autocomplete`, `Listbox`, `OptionList` | `Combobox`, `Select` |
| `ActionList` | `Menu` |
| `Box`, `BlockStack`, `InlineStack`, `InlineGrid`, `Bleed`, `FormLayout` | `Frame`, `Stack` |
| `KeyboardKey` | `Kbd` |
| `SkeletonBodyText`, `SkeletonDisplayText`, `SkeletonThumbnail` | `Skeleton` |
| `Scrollable` | GPUI's own `overflow_y_scroll` |

Left out on purpose, because they are the frame of the Shopify admin rather than parts of a
screen: `Frame`, `TopBar`, `Navigation`, `FullscreenBar`, `AppProvider`, `AccountConnection`,
`FooterHelp`, `ExceptionList`, `IndexFilters`, `Sticky`.

## Gallery

Every component on one screen:

```sh
cargo run --example gallery
BRII_THEME=light cargo run --example gallery
```

## License

[MIT](LICENSE). The icons are from [Lucide](https://lucide.dev), under the ISC license in
[`assets/icons/LICENSE`](assets/icons/LICENSE).
