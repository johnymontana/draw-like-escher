mod chart;
mod form;
mod model;
mod store;
mod ui;

use anyhow::Result;
use gpui::{prelude::*, *};
use gpui_component::{Root, Theme, ThemeMode};
use store::Stores;
use ui::Desk;

fn main() -> Result<()> {
    let stores = Stores::locate()?;
    Application::new().run(move |cx: &mut App| {
        gpui_component::init(cx);
        Theme::change(ThemeMode::Light, None, cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1120.), px(770.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Project Desk".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let desk = cx.new(|cx| Desk::new(stores.clone(), window, cx));
                cx.new(|cx| Root::new(desk, window, cx))
            },
        )
        .expect("Could not open the Project Desk window");
        cx.activate(true);
    });
    Ok(())
}
