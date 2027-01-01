//! Every brii component on one screen. Run with `cargo run --example gallery`; the button at the
//! top switches between the light and the dark theme. `BRII_THEME=light` or `dark` picks the
//! theme it opens with; otherwise it follows the system.

use brii::{
  AlertDialog, Appearance, AppliedFilter, Avatar, AvatarSize, Background, Banner, Border,
  Breadcrumbs, Button, ButtonGroup, ButtonGroupItem, ButtonVariant, CalendarState, Checkbox,
  Collapsible, ColorPicker, ColorPickerState, Combobox, ContextMenu, ControlSize, DataColumn,
  DataTable, DatePicker, DescriptionList, DropZone, DroppedFiles, EmptyState, Filters,
  HeadingLevel, HourCycle, HoverCard, IconName, IndexTable, InlineError, InputState, Link,
  MediaCard, Menu, MenuItem, Modal, NavigationItem, NavigationList, NavigationSection, NumberField,
  OtpState, Pagination, PinInput, Popover, ProgressBar, RadioGroup, RadioOption, Radius,
  RangeSlider, ResourceItem, ResourceList, Select, SelectOption, Sheet, Skeleton, Slider,
  SliderState, SortDirection, Space, Spinner, Stepper, Switch, TabItem, Tabs, Tag, TextArea,
  TextColor, TextField, TextareaState, Theme, Thumbnail, TimeField, TimeFieldState, Toast, Tone,
  Tooltip, Tree, TreeItem, TreeState, VideoThumbnail, badge, divider, frame, heading, hstack, kbd,
  paragraph, stack, text,
};
use gpui::{
  App, Bounds, Context, Entity, IntoElement, Render, SharedString, Window, WindowBounds,
  WindowOptions, div, prelude::*, px, size,
};

struct Gallery {
  name: Entity<InputState>,
  note: Entity<TextareaState>,
  starts_at: Entity<TimeFieldState>,
  code: Entity<OtpState>,
  email: Entity<InputState>,
  quantity: Entity<InputState>,
  country: Entity<InputState>,
  ship_on: Entity<CalendarState>,
  accent: Entity<ColorPickerState>,
  sort: (usize, SortDirection),
  range: SharedString,
  editing: bool,
  search: Entity<InputState>,
  volume: Entity<SliderState>,
  price: Entity<SliderState>,
  uploaded: SharedString,
  customer_search: Entity<InputState>,
  in_usa: bool,
  picked_customers: Vec<usize>,
  picked_orders: Vec<usize>,
  notifications: bool,
  updates: bool,
  terms: bool,
  dark_mode: bool,
  language: Option<SharedString>,
  last_action: SharedString,
  banner_shown: bool,
  tags: Vec<SharedString>,
  shipping: SharedString,
  tab: SharedString,
  page: usize,
  place: SharedString,
  step: usize,
  files: Entity<TreeState>,
  deleting: bool,
  removing: bool,
  details_open: bool,
}

impl Gallery {
  fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    Self {
      name: cx.new(|cx| InputState::new(window, cx).placeholder("Ada Lovelace")),
      note: cx.new(|cx| {
        TextareaState::new(window, cx)
          .auto_grow(3, 8)
          .placeholder("Add a note for the team")
      }),
      starts_at: cx.new(|cx| TimeFieldState::new(window, cx).hour_cycle(HourCycle::H12)),
      code: cx.new(|cx| OtpState::new(6, window, cx)),
      email: cx.new(|cx| InputState::new(window, cx).default_value("ada@")),
      quantity: cx.new(|cx| {
        InputState::new(window, cx)
          .step(1.0)
          .min(1.0)
          .max(99.0)
          .default_value("1")
      }),
      country: cx.new(|cx| InputState::new(window, cx).placeholder("Type a country")),
      ship_on: cx.new(|cx| CalendarState::new(window, cx)),
      accent: cx.new(|cx| ColorPickerState::new(window, cx).default_value(gpui::rgb(0x6d5cf5))),
      sort: (2, SortDirection::Descending),
      range: "week".into(),
      editing: false,
      search: cx.new(|cx| InputState::new(window, cx).placeholder("Search components")),
      volume: cx.new(|_| {
        SliderState::new()
          .min(0.0)
          .max(100.0)
          .step(1.0)
          .default_value(40.0)
      }),
      price: cx.new(|_| {
        SliderState::new()
          .min(0.0)
          .max(500.0)
          .step(5.0)
          .default_value(50.0..200.0)
      }),
      uploaded: "Nothing added yet".into(),
      customer_search: cx.new(|cx| InputState::new(window, cx).placeholder("Search customers")),
      in_usa: true,
      picked_customers: Vec::new(),
      picked_orders: vec![1],
      notifications: true,
      updates: false,
      terms: false,
      dark_mode: Theme::of(cx).appearance == Appearance::Dark,
      language: Some("en".into()),
      last_action: "Nothing yet".into(),
      banner_shown: true,
      tags: ["Design", "Rust", "Accessibility"]
        .map(SharedString::from)
        .to_vec(),
      shipping: "standard".into(),
      tab: "all".into(),
      page: 1,
      place: "orders".into(),
      step: 2,
      files: cx.new(|cx| {
        TreeState::new(cx).items([
          TreeItem::new("src", "src").expanded(true).children([
            TreeItem::new("src/components", "components").children([
              TreeItem::new("src/components/button.rs", "button.rs"),
              TreeItem::new("src/components/tree.rs", "tree.rs"),
            ]),
            TreeItem::new("src/lib.rs", "lib.rs"),
          ]),
          TreeItem::new("Cargo.toml", "Cargo.toml"),
          TreeItem::new("README.md", "README.md"),
        ])
      }),
      deleting: false,
      removing: false,
      details_open: false,
    }
  }
}

impl Render for Gallery {
  fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let theme = *Theme::of(cx);
    let tones = [
      ("Neutral", Tone::Neutral),
      ("Info", Tone::Info),
      ("Success", Tone::Success),
      ("Caution", Tone::Caution),
      ("Warning", Tone::Warning),
      ("Critical", Tone::Critical),
    ];
    let email_error = (!self.email.read(cx).value().contains('.'))
      .then_some("Enter an email such as ada@example.com.");

    div()
      .id("gallery")
      .size_full()
      .overflow_y_scroll()
      .bg(theme.palette.background)
      .font_family(".SystemUIFont")
      .child(
        stack()
          .gap(Space::Large300)
          .p(Space::Large400.px())
          .child(
            hstack()
              .justify(brii::Justify::SpaceBetween)
              .child(heading("brii").level(HeadingLevel::Title))
              .child(
                Button::new("theme", "Switch theme")
                  .tooltip(Tooltip::text("Switch between light and dark").shortcut(["⌘", "T"]))
                  .on_click(cx.listener(|this, _, _, cx| {
                    this.dark_mode = !this.dark_mode;
                    brii::set_theme(theme_for(this.dark_mode), cx);
                  })),
              ),
          )
          .child(section(
            "Buttons",
            hstack()
              .gap(Space::Small200)
              .wrap(true)
              .child(Button::new("primary", "Save").variant(ButtonVariant::Primary))
              .child(Button::new("secondary", "Cancel"))
              .child(Button::new("tertiary", "More").variant(ButtonVariant::Tertiary))
              .child(
                Button::new("delete", "Delete")
                  .variant(ButtonVariant::Primary)
                  .tone(Tone::Critical),
              )
              .child(Button::new("remove", "Remove").tone(Tone::Critical))
              .child(Button::new("small", "Small").size(ControlSize::Small))
              .child(Button::new("disabled", "Disabled").disabled(true)),
          ))
          .child(section(
            "Text fields",
            stack()
              .gap(Space::Large100)
              .child(
                TextField::new(&self.name)
                  .label("Name")
                  .details("As it appears on your ID."),
              )
              .child(
                TextField::new(&self.email)
                  .label("Email")
                  .error(email_error),
              )
              .child(TextField::new(&self.search).prefix(IconName::Search))
              .child(
                TextArea::new(&self.note)
                  .label("Note")
                  .details("It grows with the text, up to eight lines."),
              )
              .child(
                hstack()
                  .gap(Space::Large100)
                  .items_start()
                  .child(TimeField::new("starts-at", &self.starts_at).label("Starts at"))
                  .child(PinInput::new("code", &self.code).label("Verification code")),
              ),
          ))
          .child(section(
            "Selection",
            stack()
              .gap(Space::Large100)
              .child(
                RadioGroup::new("shipping")
                  .label("Shipping")
                  .options([
                    RadioOption::new("standard", "Standard").details("3 to 5 business days."),
                    RadioOption::new("express", "Express").details("The next business day."),
                    RadioOption::new("pickup", "Pickup").disabled(true),
                  ])
                  .value(Some(self.shipping.clone()))
                  .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                    this.shipping = value.clone();
                    cx.notify();
                  })),
              )
              .child(
                Checkbox::new("notifications")
                  .label("Notifications")
                  .details("Get a notice when a task finishes.")
                  .checked(self.notifications)
                  .on_change(cx.listener(|this, checked, _, cx| {
                    this.notifications = *checked;
                    cx.notify();
                  })),
              )
              .child(
                Checkbox::new("all")
                  .label("Select all")
                  .indeterminate(self.updates != self.terms)
                  .checked(self.updates && self.terms)
                  .on_change(cx.listener(|this, checked, _, cx| {
                    this.updates = *checked;
                    this.terms = *checked;
                    cx.notify();
                  })),
              )
              .child(
                stack()
                  .gap(Space::Small200)
                  .pl(Space::Large300.px())
                  .child(
                    Checkbox::new("updates")
                      .label("Product updates")
                      .checked(self.updates)
                      .on_change(cx.listener(|this, checked, _, cx| {
                        this.updates = *checked;
                        cx.notify();
                      })),
                  )
                  .child(
                    Checkbox::new("terms")
                      .label("Terms changes")
                      .checked(self.terms)
                      .on_change(cx.listener(|this, checked, _, cx| {
                        this.terms = *checked;
                        cx.notify();
                      })),
                  ),
              )
              .child(Checkbox::new("off").label("Disabled").disabled(true))
              .child(divider())
              .child(
                Switch::new("dark")
                  .label("Dark mode")
                  .checked(self.dark_mode)
                  .on_change(cx.listener(|this, checked, _, cx| {
                    this.dark_mode = *checked;
                    brii::set_theme(theme_for(this.dark_mode), cx);
                  })),
              )
              .child(Switch::new("locked").label("Disabled").disabled(true))
              .child(divider())
              .child(
                div().w(px(260.0)).child(
                  Select::new("language")
                    .label("Language")
                    .options([
                      SelectOption::new("en", "English"),
                      SelectOption::new("es", "Español"),
                      SelectOption::new("fr", "Français"),
                      SelectOption::new("ja", "日本語"),
                    ])
                    .value(self.language.clone())
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                      this.language = Some(value.clone());
                      cx.notify();
                    })),
                ),
              )
              .child(Slider::new(&self.volume).label("Volume").show_value(true)),
          ))
          .child(section(
            "Menus and links",
            stack()
              .gap(Space::Base)
              .child(
                hstack()
                  .gap(Space::Base)
                  .child(
                    Menu::new("file", Button::new("file-button", "File")).items([
                      MenuItem::action("Rename", {
                        let this = cx.entity();
                        move |_, cx| record(&this, "Rename", cx)
                      })
                      .shortcut("⌘R"),
                      MenuItem::action("Duplicate", {
                        let this = cx.entity();
                        move |_, cx| record(&this, "Duplicate", cx)
                      })
                      .shortcut("⌘D"),
                      MenuItem::action("Archive", |_, _| {}).disabled(true),
                      MenuItem::separator(),
                      MenuItem::action("Delete", {
                        let this = cx.entity();
                        move |_, cx| record(&this, "Delete", cx)
                      })
                      .tone(Tone::Critical),
                    ]),
                  )
                  .child(
                    text(format!("Last action: {}", self.last_action)).color(TextColor::Subdued),
                  ),
              )
              .child(
                hstack()
                  .gap(Space::Base)
                  .child(
                    Link::new("docs", "Open gpui-kit's docs").href("https://gpui-kit.com/base/"),
                  )
                  .child(Link::new("remove-link", "Remove account").tone(Tone::Critical)),
              )
              .child(
                hstack()
                  .gap(Space::Small200)
                  .child(text("Open the command palette with").color(TextColor::Subdued))
                  .child(kbd(["⌘", "K"])),
              ),
          ))
          .child(section(
            "Badges",
            stack()
              .gap(Space::Small200)
              .child(
                hstack()
                  .gap(Space::Small200)
                  .children(tones.map(|(label, tone)| badge(label).tone(tone))),
              )
              .child(
                hstack()
                  .gap(Space::Small200)
                  .children(tones.map(|(label, tone)| badge(label).tone(tone).strong(true))),
              ),
          ))
          .child(section(
            "Tabs",
            stack()
              .gap(Space::Base)
              .child(
                Tabs::new("orders")
                  .tabs([
                    TabItem::new("all", "All"),
                    TabItem::new("open", "Open"),
                    TabItem::new("closed", "Closed"),
                    TabItem::new("archived", "Archived").disabled(true),
                  ])
                  .selected(self.tab.clone())
                  .on_select(cx.listener(|this, value: &SharedString, _, cx| {
                    this.tab = value.clone();
                    cx.notify();
                  })),
              )
              .child(text(format!("Showing {} orders", self.tab)).color(TextColor::Subdued))
              .child(
                Pagination::new("pages")
                  .page(self.page)
                  .pages(5)
                  .on_change(cx.listener(|this, page: &usize, _, cx| {
                    this.page = *page;
                    cx.notify();
                  })),
              ),
          ))
          .child(section("Navigation", {
            let gallery = cx.entity();
            let crumb = |label: &'static str| {
              let gallery = gallery.clone();
              move |_: &mut Window, cx: &mut App| {
                gallery.update(cx, |this, cx| {
                  this.last_action = format!("Went up to {label}").into();
                  cx.notify();
                })
              }
            };
            stack()
              .gap(Space::Large100)
              .child(
                Breadcrumbs::new("path")
                  .link("Products", crumb("Products"))
                  .link("Shoes", crumb("Shoes"))
                  .current("Trail runner"),
              )
              .child(
                Stepper::new("checkout")
                  .steps(["Cart", "Shipping", "Payment", "Review"])
                  .current(self.step)
                  .on_select({
                    let gallery = gallery.clone();
                    move |step, _, cx| {
                      gallery.update(cx, |this, cx| {
                        this.step = step;
                        cx.notify();
                      })
                    }
                  }),
              )
              .child(
                hstack()
                  .gap(Space::Large100)
                  .items_start()
                  .child(
                    div().w(px(220.0)).child(
                      NavigationList::new("main")
                        .section(
                          NavigationSection::new().items([
                            NavigationItem::new("home", "Home").icon(IconName::Inbox),
                            NavigationItem::new("orders", "Orders")
                              .icon(IconName::Upload)
                              .badge("12")
                              .children([
                                NavigationItem::new("drafts", "Drafts"),
                                NavigationItem::new("abandoned", "Abandoned checkouts"),
                              ]),
                            NavigationItem::new("calendar", "Calendar").icon(IconName::Calendar),
                            NavigationItem::new("reports", "Reports")
                              .icon(IconName::Search)
                              .disabled(true),
                          ]),
                        )
                        .section(NavigationSection::new().title("Sales channels").items([
                          NavigationItem::new("store", "Online store").icon(IconName::ExternalLink),
                        ]))
                        .selected(self.place.clone())
                        .on_select(cx.listener(|this, value: &SharedString, _, cx| {
                          this.place = value.clone();
                          cx.notify();
                        })),
                    ),
                  )
                  .child(
                    Tree::new(&self.files)
                      .label("Files")
                      .w(px(240.0))
                      .h(px(200.0)),
                  ),
              )
          }))
          .child(section("Data", {
            let mut orders = vec![
              ("#1001", "Ada Lovelace", 42.0_f64),
              ("#1002", "Grace Hopper", 18.5),
              ("#1003", "Alan Turing", 7.25),
            ];
            let (column, direction) = self.sort;
            orders.sort_by(|a, b| {
              let order = match column {
                0 => a.0.cmp(b.0),
                1 => a.1.cmp(b.1),
                _ => a.2.total_cmp(&b.2),
              };
              if direction == SortDirection::Descending {
                order.reverse()
              } else {
                order
              }
            });
            DataTable::new("order-table")
              .label("Orders")
              .columns([
                DataColumn::new("Order").sortable(),
                DataColumn::new("Customer").sortable(),
                DataColumn::new("Total").numeric().sortable(),
              ])
              .rows(orders.into_iter().map(|(order, customer, total)| {
                [
                  order.to_string(),
                  customer.to_string(),
                  format!("${total:.2}"),
                ]
              }))
              .sort(column, direction)
              .on_sort(cx.listener(|this, sort: &(usize, SortDirection), _, cx| {
                this.sort = *sort;
                cx.notify();
              }))
          }))
          .child(section(
            "Pickers",
            hstack()
              .gap(Space::Large100)
              .align(brii::Align::Start)
              .child(
                div()
                  .w(px(240.0))
                  .child(DatePicker::new("ship-on", &self.ship_on).label("Ship on")),
              )
              .child(div().w(px(220.0)).child(
                Combobox::new(&self.country).label("Country").options([
                  SelectOption::new("ca", "Canada"),
                  SelectOption::new("mx", "Mexico"),
                  SelectOption::new("ma", "Morocco"),
                  SelectOption::new("pe", "Peru"),
                ]),
              ))
              .child(
                ColorPicker::new("accent", &self.accent)
                  .label("Accent")
                  .swatches([
                    gpui::rgb(0x6d5cf5).into(),
                    gpui::rgb(0xe5484d).into(),
                    gpui::rgb(0x30a46c).into(),
                    gpui::rgb(0xf5a524).into(),
                    gpui::rgb(0x0090ff).into(),
                  ]),
              ),
          ))
          .child(section(
            "Ranges and files",
            hstack()
              .gap(Space::Large100)
              .align(brii::Align::Start)
              .child(
                div().w(px(260.0)).child(
                  RangeSlider::new(&self.price)
                    .label("Price")
                    .show_value(true),
                ),
              )
              .child(
                stack()
                  .gap(Space::Small300)
                  .w(px(320.0))
                  .child(
                    DropZone::new("images")
                      .label("Product images")
                      .hint("PNG or JPG")
                      .accept(["png", "jpg", "jpeg"])
                      .multiple(true)
                      .on_drop(cx.listener(|this, files: &DroppedFiles, _, cx| {
                        this.uploaded = format!(
                          "{} added, {} turned away",
                          files.accepted.len(),
                          files.rejected.len()
                        )
                        .into();
                        cx.notify();
                      })),
                  )
                  .child(text(self.uploaded.clone()).color(TextColor::Subdued)),
              ),
          ))
          .child(section("Records", {
            let customers = [
              ("Mae Jemison", "Decatur, USA", "4 orders"),
              ("Ellen Ochoa", "Los Angeles, USA", "2 orders"),
              (
                "Katherine Johnson",
                "White Sulphur Springs, USA",
                "7 orders",
              ),
            ];
            stack()
              .gap(Space::Base)
              .child(
                ResourceList::new("customers")
                  .resource_name("customer", "customers")
                  .filters(
                    Filters::new("customer-filters", &self.customer_search)
                      .child(
                        Button::new("location", "Location")
                          .size(ControlSize::Small)
                          .on_click(cx.listener(|this, _, _, cx| {
                            this.in_usa = true;
                            cx.notify();
                          })),
                      )
                      .applied(
                        self
                          .in_usa
                          .then(|| AppliedFilter::new("location", "Location: USA")),
                      )
                      .on_remove(cx.listener(|this, _: &SharedString, _, cx| {
                        this.in_usa = false;
                        cx.notify();
                      }))
                      .on_clear_all({
                        let gallery = cx.entity();
                        move |_, cx| {
                          gallery.update(cx, |gallery, cx| {
                            gallery.in_usa = false;
                            cx.notify();
                          })
                        }
                      }),
                  )
                  .items(customers.into_iter().map(|(name, place, orders)| {
                    ResourceItem::new(name)
                      .details(place)
                      .details(orders)
                      .media(Avatar::new(name, name).size(AvatarSize::Small))
                      .on_open({
                        let gallery = cx.entity();
                        move |_, cx| {
                          gallery.update(cx, |gallery, cx| {
                            gallery.last_action = format!("Opened {name}").into();
                            cx.notify();
                          })
                        }
                      })
                  }))
                  .selected(self.picked_customers.clone())
                  .on_select(cx.listener(|this, picked: &Vec<usize>, _, cx| {
                    this.picked_customers = picked.clone();
                    cx.notify();
                  }))
                  .bulk_actions([Button::new("tag-customers", "Add tag")
                    .size(ControlSize::Small)
                    .into_any_element()]),
              )
              .child(
                IndexTable::new("picked-orders")
                  .label("Orders to fulfil")
                  .resource_name("order", "orders")
                  .columns([
                    DataColumn::new("Order"),
                    DataColumn::new("Customer"),
                    DataColumn::new("Total").numeric(),
                  ])
                  .rows([
                    ["#1004", "Mae Jemison", "$64.00"],
                    ["#1005", "Ellen Ochoa", "$12.75"],
                    ["#1006", "Katherine Johnson", "$230.10"],
                  ])
                  .selected(self.picked_orders.clone())
                  .on_select(cx.listener(|this, picked: &Vec<usize>, _, cx| {
                    this.picked_orders = picked.clone();
                    cx.notify();
                  }))
                  .bulk_actions([
                    Button::new("fulfil", "Fulfil")
                      .size(ControlSize::Small)
                      .into_any_element(),
                    Button::new("print", "Print labels")
                      .size(ControlSize::Small)
                      .variant(ButtonVariant::Tertiary)
                      .into_any_element(),
                  ]),
              )
          }))
          .child(section(
            "Media cards",
            stack()
              .gap(Space::Base)
              .child(
                MediaCard::new("editor-tour")
                  .title("Get to know the editor")
                  .description("A two-minute tour of the tools you will use most.")
                  .media(
                    VideoThumbnail::new("editor-tour-video", "Editor tour")
                      .length(124)
                      .watched(40)
                      .on_play({
                        let gallery = cx.entity();
                        move |_, cx| {
                          gallery.update(cx, |gallery, cx| {
                            gallery.last_action = "Played the editor tour".into();
                            cx.notify();
                          })
                        }
                      }),
                  )
                  .actions([
                    Button::new("start-tour", "Start the tour")
                      .variant(ButtonVariant::Primary)
                      .into_any_element(),
                    Button::new("later", "Later")
                      .variant(ButtonVariant::Tertiary)
                      .into_any_element(),
                  ])
                  .on_dismiss({
                    let gallery = cx.entity();
                    move |_, cx| {
                      gallery.update(cx, |gallery, cx| {
                        gallery.last_action = "Dismissed the tour".into();
                        cx.notify();
                      })
                    }
                  }),
              )
              .child(
                div().w(px(300.0)).child(
                  MediaCard::new("shortcuts")
                    .portrait(true)
                    .title("Work faster with shortcuts")
                    .description("Press ⌘K anywhere to find a command.")
                    .media(VideoThumbnail::new("shortcuts-video", "Shortcuts").length(45))
                    .actions([
                      Button::new("shortcuts-learn", "See all shortcuts").into_any_element()
                    ]),
                ),
              ),
          ))
          .child(section(
            "Groups and panels",
            stack()
              .gap(Space::Base)
              .child(
                ButtonGroup::new("range")
                  .items([
                    ButtonGroupItem::new("day", "Day"),
                    ButtonGroupItem::new("week", "Week"),
                    ButtonGroupItem::new("month", "Month"),
                  ])
                  .selected(self.range.clone())
                  .on_select(cx.listener(|this, value: &SharedString, _, cx| {
                    this.range = value.clone();
                    cx.notify();
                  })),
              )
              .child(
                div()
                  .w(px(200.0))
                  .child(NumberField::new(&self.quantity).label("Quantity")),
              )
              .child(
                hstack()
                  .gap(Space::Small200)
                  .child(
                    Popover::new("filters", Button::new("filters-button", "Filters"))
                      .child(Checkbox::new("filter-paid").label("Paid"))
                      .child(Checkbox::new("filter-unfulfilled").label("Unfulfilled")),
                  )
                  .child(
                    Button::new("edit-customer", "Edit customer…").on_click(cx.listener(
                      |this, _, _, cx| {
                        this.editing = true;
                        cx.notify();
                      },
                    )),
                  ),
              ),
          ))
          .child(section(
            "Modal and toasts",
            hstack()
              .gap(Space::Small200)
              .child(
                Button::new("delete-file", "Delete file…")
                  .tone(Tone::Critical)
                  .on_click(cx.listener(|this, _, _, cx| {
                    this.deleting = true;
                    cx.notify();
                  })),
              )
              .child(
                Button::new("remove-products", "Remove products…").on_click(cx.listener(
                  |this, _, _, cx| {
                    this.removing = true;
                    cx.notify();
                  },
                )),
              )
              .child(Button::new("show-toast", "Save").on_click(|_, window, cx| {
                brii::toast(Toast::new("Your changes were saved"), window, cx)
              }))
              .child(Button::new("show-error", "Pay").on_click(|_, window, cx| {
                brii::toast(
                  Toast::new("The payment didn't go through").tone(Tone::Critical),
                  window,
                  cx,
                )
              })),
          ))
          .child(section("Context menu and hover card", {
            let gallery = cx.entity();
            let pick = |action: &'static str| {
              let gallery = gallery.clone();
              move |_: &mut Window, cx: &mut App| record(&gallery, action, cx)
            };
            hstack()
              .gap(Space::Large100)
              .items_center()
              .child(
                ContextMenu::new(
                  "file-menu",
                  frame()
                    .padding(Space::Base)
                    .border(Border::Base)
                    .radius(Radius::Base)
                    .child(text("Right-click this file, or press Shift-F10 on it"))
                    .child(Button::new("context-file", "notes.txt")),
                )
                .items([
                  MenuItem::action("Rename", pick("Renamed notes.txt")).shortcut("F2"),
                  MenuItem::action("Duplicate", pick("Duplicated notes.txt")),
                  MenuItem::separator(),
                  MenuItem::action("Delete", pick("Deleted notes.txt")).tone(Tone::Critical),
                ]),
              )
              .child(
                HoverCard::new("ada-card", Link::new("ada", "Ada Lovelace"))
                  .child(text("Ada Lovelace").weight(brii::TextWeight::Semibold))
                  .child(
                    paragraph("Wrote the first program, for a machine that was never built.")
                      .color(TextColor::Subdued),
                  ),
              )
          }))
          .child(section(
            "Feedback",
            stack()
              .gap(Space::Base)
              .when(self.banner_shown, |this| {
                this.child(
                  Banner::new("update")
                    .title("A new version is ready")
                    .child(paragraph("Restart to finish updating."))
                    .on_dismiss({
                      let gallery = cx.entity();
                      move |_, cx| {
                        gallery.update(cx, |gallery, cx| {
                          gallery.banner_shown = false;
                          cx.notify();
                        })
                      }
                    }),
                )
              })
              .child(
                Banner::new("saved")
                  .tone(Tone::Success)
                  .title("Your changes were saved"),
              )
              .child(
                Banner::new("quota")
                  .tone(Tone::Warning)
                  .title("You are close to your storage limit")
                  .child(paragraph("Remove old files or upgrade your plan.")),
              )
              .child(
                Banner::new("failed")
                  .tone(Tone::Critical)
                  .title("The payment didn't go through"),
              )
              .child(
                ProgressBar::new("upload")
                  .progress(65.0)
                  .label("Uploading photos"),
              )
              .child(
                ProgressBar::new("failed-upload")
                  .progress(30.0)
                  .tone(Tone::Critical)
                  .label("Failed upload"),
              )
              .child(
                ProgressBar::new("sync")
                  .indeterminate(true)
                  .label("Syncing"),
              )
              .child(
                hstack()
                  .gap(Space::Small200)
                  .child(Spinner::new("orders-loading"))
                  .child(text("Loading orders").color(TextColor::Subdued)),
              ),
          ))
          .child(section(
            "Details",
            stack()
              .gap(Space::Base)
              .child(
                hstack()
                  .gap(Space::Base)
                  .child(Thumbnail::new("shirt", "Blue shirt"))
                  .child(
                    DescriptionList::new("order")
                      .item("Status", text("Paid"))
                      .item("Total", text("$42.00")),
                  ),
              )
              .child(
                brii::List::new("steps")
                  .numbered(true)
                  .child(text("Add products"))
                  .child(text("Set up payments")),
              )
              .child(
                Collapsible::new("details", "Shipping details")
                  .open(self.details_open)
                  .on_toggle(cx.listener(|this, open: &bool, _, cx| {
                    this.details_open = *open;
                    cx.notify();
                  }))
                  .child(paragraph("Standard, 3 to 5 days.")),
              )
              .child(InlineError::new(
                "address",
                "The address could not be checked",
              ))
              .child(Skeleton::new("loading").lines(3))
              .child(
                EmptyState::new("returns")
                  .heading("No returns yet")
                  .child(paragraph("Returns show here once a customer asks for one.")),
              ),
          ))
          .child(section(
            "Tags and avatars",
            stack()
              .gap(Space::Base)
              .child(hstack().gap(Space::Small200).children(
                self.tags.iter().cloned().enumerate().map(|(index, label)| {
                  let removed = label.clone();
                  Tag::new(("tag", index), label).on_remove({
                    let gallery = cx.entity();
                    move |_, cx| {
                      gallery.update(cx, |gallery, cx| {
                        gallery.tags.retain(|tag| *tag != removed);
                        cx.notify();
                      })
                    }
                  })
                }),
              ))
              .child(
                hstack()
                  .gap(Space::Small200)
                  .child(Avatar::new("ada-small", "Ada Lovelace").size(AvatarSize::Small))
                  .child(Avatar::new("grace", "Grace Hopper"))
                  .child(Avatar::new("alan", "Alan Turing").size(AvatarSize::Large)),
              ),
          ))
          .child(section(
            "Text",
            stack()
              .gap(Space::Small300)
              .child(heading("Section heading"))
              .child(heading("Subsection heading").level(HeadingLevel::Subsection))
              .child(paragraph(
                "A paragraph wraps across lines. It is for prose that explains a screen or a \
                 setting, and it reads best when its lines are not too long.",
              ))
              .child(text("Subdued text, for details").color(TextColor::Subdued))
              .child(text("Critical text, for an error").tone(Tone::Critical))
              .child(text("Monospaced: ~/Developer/personal/brii").mono()),
          )),
      )
      .child({
        let gallery = cx.entity();
        Sheet::new("customer-sheet")
          .open(self.editing)
          .title("Edit customer")
          .child(TextField::new(&self.name).label("Name"))
          .on_close(move |_, cx| {
            gallery.update(cx, |gallery, cx| {
              gallery.editing = false;
              cx.notify();
            })
          })
      })
      .child({
        let gallery = cx.entity();
        let close = move |cx: &mut App| {
          gallery.update(cx, |gallery, cx| {
            gallery.deleting = false;
            cx.notify();
          })
        };
        let (cancel, delete) = (close.clone(), close.clone());
        Modal::new("delete-modal")
          .open(self.deleting)
          .title("Delete the file?")
          .child(paragraph(
            "You can't undo this. The file is removed for everyone it was shared with.",
          ))
          .actions([
            Button::new("cancel-delete", "Cancel").on_click(move |_, _, cx| cancel(cx)),
            Button::new("confirm-delete", "Delete")
              .variant(ButtonVariant::Primary)
              .tone(Tone::Critical)
              .on_click(move |_, _, cx| delete(cx)),
          ])
          .on_close(move |_, cx| close(cx))
      })
      .child({
        let gallery = cx.entity();
        let close = move |cx: &mut App| {
          gallery.update(cx, |gallery, cx| {
            gallery.removing = false;
            cx.notify();
          })
        };
        let remove = close.clone();
        AlertDialog::new("remove-alert")
          .open(self.removing)
          .title("Remove 3 products?")
          .description("They leave every sales channel. You can't undo this.")
          .confirm("Remove", move |_, cx| remove(cx))
          .on_cancel(move |_, cx| close(cx))
      })
  }
}

/// Writes down which menu action ran, to show it beside the menu.
fn record(gallery: &Entity<Gallery>, action: &'static str, cx: &mut App) {
  gallery.update(cx, |gallery, cx| {
    gallery.last_action = action.into();
    cx.notify();
  });
}

fn theme_for(dark: bool) -> Theme {
  if dark { Theme::dark() } else { Theme::light() }
}

/// A titled card holding one group of examples.
fn section(title: &'static str, content: impl IntoElement) -> impl IntoElement {
  frame()
    .padding(Space::Large100)
    .background(Background::Surface)
    .border(Border::Base)
    .radius(Radius::Large)
    .gap(Space::Base.px())
    .child(heading(title).level(HeadingLevel::Subsection))
    .child(divider())
    .child(content)
}

fn main() {
  gpui_platform::application()
    .with_assets(brii::Assets)
    .run(|cx: &mut App| {
      let theme = match std::env::var("BRII_THEME").as_deref() {
        Ok("light") => Theme::light(),
        Ok("dark") => Theme::dark(),
        _ => match cx.window_appearance() {
          gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark => Theme::dark(),
          _ => Theme::light(),
        },
      };
      brii::init(theme, cx);
      let bounds = Bounds::centered(None, size(px(820.0), px(900.0)), cx);
      let opened = cx.open_window(
        WindowOptions {
          window_bounds: Some(WindowBounds::Windowed(bounds)),
          ..Default::default()
        },
        |window, cx| {
          let gallery = cx.new(|cx| Gallery::new(window, cx));
          // gpui-base's root moves focus with Tab and hosts popups such as menus.
          cx.new(|cx| gpui_base::Root::new(gallery, window, cx))
        },
      );
      cx.spawn(async move |_| {
        opened.await.expect("the gallery window opens");
      })
      .detach();
      cx.activate(true);
    });
}
