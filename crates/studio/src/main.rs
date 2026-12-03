mod atlas_booklet;
mod coach;
mod guides;
mod paper_screens;
mod player;
mod printing;
mod revision;
mod terrain;
mod theme;
mod tile;

use gpui::{
    App, Application, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, actions,
    prelude::*, px, size,
};
use gpui_component::{Root, Theme, ThemeMode};
use player::Player;
use std::borrow::Cow;
use studio_curriculum::{Pack, studio_resources};

actions!(studio, [QuitStudio]);

fn main() -> anyhow::Result<()> {
    let pack = Pack::load(studio_resources()?)?;
    Application::new().run(move |cx: &mut App| {
        gpui_component::init(cx);
        Theme::change(ThemeMode::Light, None, cx);
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(include_bytes!(
                "../assets/LiberationSerif-Regular.ttf"
            ))])
            .expect("load bundled studio typeface");
        let modifier = if cfg!(target_os = "macos") {
            "cmd-q"
        } else {
            "ctrl-q"
        };
        cx.bind_keys([KeyBinding::new(modifier, QuitStudio, None)]);
        cx.on_action(|_: &QuitStudio, cx| cx.quit());
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(980.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Drawing Studio".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let studio = cx.new(|cx| Player::new(pack, window, cx));
                cx.new(|cx| Root::new(studio, window, cx))
            },
        )
        .expect("open the Drawing Studio window");
        cx.activate(true);
    });
    Ok(())
}
