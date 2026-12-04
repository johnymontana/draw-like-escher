//! A test window that draws every studio icon beside its name, through the studio's own asset
//! source, at the studio's type size or at twice it. It is not part of the studio and has no
//! learner-facing controls: it exists so the icons can be seen at 100% and 200% text on each
//! desktop.
//!
//!     cargo run --locked --offline -p drawing-studio --example icon_sheet        # 100% text
//!     cargo run --locked --offline -p drawing-studio --example icon_sheet -- 2   # 200% text
#[allow(dead_code)]
#[path = "../src/icons.rs"]
mod icons;
#[allow(dead_code)]
#[path = "../src/theme.rs"]
mod theme;

use gpui::{prelude::*, *};
use std::borrow::Cow;

struct Sheet {
    scale: f32,
}

impl Render for Sheet {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(16. * self.scale));
        let names = icons::ICONS.iter().map(|(path, _)| {
            path.trim_start_matches("icons/")
                .trim_end_matches(".svg")
                .to_string()
        });
        div()
            .size_full()
            .bg(theme::rgb(theme::BENCH))
            .font_family(theme::BODY_FAMILY)
            .p(theme::GAP_SECTION)
            .child(
                div()
                    .map(theme::sheet)
                    .p(theme::SHEET_PAD)
                    .flex()
                    .flex_col()
                    .gap(theme::GAP_ROW)
                    .child(
                        div()
                            .font_family(theme::DISPLAY_FAMILY)
                            .text_size(theme::LESSON_TITLE_SIZE)
                            .child(format!("Studio icons at {}% text", self.scale * 100.)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(theme::GAP_BLOCK)
                            .children(names.map(|name| {
                                div()
                                    .w(rems(10.))
                                    .flex()
                                    .items_center()
                                    .gap(theme::GAP_ROW)
                                    .child(icons::icon(&name).text_color(theme::rgb(theme::TEXT)))
                                    .child(name)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(theme::GAP_BLOCK)
                            .items_center()
                            .child(icons::icon("crosshair").text_color(theme::rgb(theme::ACCENT)))
                            .child("The studio shows")
                            .child(icons::icon("pencil").text_color(theme::rgb(theme::LEARNER)))
                            .child("The learner made"),
                    ),
            )
    }
}

fn main() {
    let scale: f32 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(1.);
    let app = gpui_platform::application().with_assets(icons::StudioAssets);
    app.run(move |cx: &mut App| {
        cx.text_system()
            .add_fonts(
                theme::BUNDLED_FONTS
                    .iter()
                    .map(|bytes| Cow::Borrowed(*bytes))
                    .collect(),
            )
            .expect("load bundled studio typefaces");
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Studio icon sheet".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(760. * scale), px(520. * scale)),
                cx,
            ))),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(|_| Sheet { scale }))
            .expect("open the icon sheet window");
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
