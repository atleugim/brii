//! Every brii component on one screen. Run with `cargo run --example gallery`; the button at the
//! top switches between the light and the dark theme.

use brii::{
  Appearance, Background, Border, Button, ButtonVariant, ControlSize, HeadingLevel, Radius, Space,
  TextColor, Theme, Tone, badge, divider, frame, heading, hstack, paragraph, stack, text,
};
use gpui::{
  App, Bounds, Context, IntoElement, Render, Window, WindowBounds, WindowOptions, div, prelude::*,
  px, size,
};

struct Gallery;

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

    div()
      .size_full()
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
                Button::new("theme", "Switch theme").on_click(move |_, _, cx| {
                  let next = match theme.appearance {
                    Appearance::Light => Theme::dark(),
                    Appearance::Dark => Theme::light(),
                  };
                  brii::init(next, cx);
                }),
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
  }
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
  gpui_platform::application().run(|cx: &mut App| {
    // `BRII_THEME=light` or `dark` picks the theme; otherwise it follows the system.
    let theme = match std::env::var("BRII_THEME").as_deref() {
      Ok("light") => Theme::light(),
      Ok("dark") => Theme::dark(),
      _ => match cx.window_appearance() {
        gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark => Theme::dark(),
        _ => Theme::light(),
      },
    };
    brii::init(theme, cx);
    let bounds = Bounds::centered(None, size(px(820.0), px(680.0)), cx);
    let opened = cx.open_window(
      WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        ..Default::default()
      },
      |_, cx| cx.new(|_| Gallery),
    );
    cx.spawn(async move |_| {
      opened.await.expect("the gallery window opens");
    })
    .detach();
    cx.activate(true);
  });
}
