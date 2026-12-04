mod atlas_booklet;
mod canvas;
mod coach;
mod demo_player;
mod drills;
mod guides;
mod icons;
mod keymap;
mod kit;
mod menus;
mod paper_screens;
mod player;
mod printing;
mod revision;
mod saved_work;
mod terrain;
mod theme;
mod tile;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_component::{Root, Theme, ThemeMode};
use keymap::QuitStudio;
use player::Player;
use std::borrow::Cow;
use studio_curriculum::{Pack, studio_resources};

fn main() -> anyhow::Result<()> {
    let pack = Pack::load(studio_resources()?)?;
    // The bundled icons, served without networking or an installed asset folder.
    let app = gpui_platform::application().with_assets(icons::StudioAssets);
    app.run(move |cx: &mut App| {
        gpui_component::init(cx);
        Theme::change(ThemeMode::Light, None, cx);
        // Text field edges, focused edge, fill and typed text from the tokens, in the look on
        // screen; the learner's chosen look is put on screen when their preferences load.
        theme::style_components(cx);
        let colors = Theme::global_mut(cx);
        // A focused field shows only its edge in the ring colour, without gpui-component's
        // outer ring.
        colors.focus_ring = false;
        // The faces every window sets in.
        colors.font_family = theme::BODY_FAMILY.into();
        colors.mono_font_family = theme::MONO_FAMILY.into();
        cx.text_system()
            .add_fonts(
                theme::BUNDLED_FONTS
                    .iter()
                    .map(|bytes| Cow::Borrowed(*bytes))
                    .collect(),
            )
            .expect("load bundled studio typefaces");
        keymap::bind(cx);
        menus::install(cx);
        cx.on_action(|_: &QuitStudio, cx| cx.quit());
        cx.on_window_closed(|cx, _| {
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
                // Wayland app_id and X11 WM_CLASS: matches the Linux desktop entry and icon.
                app_id: Some("org.drawlikeescher.DrawingStudio".into()),
                ..Default::default()
            },
            move |window, cx| {
                // The system's light or dark appearance, for a learner who chose to follow it.
                theme::follow_system(window.appearance(), cx);
                window
                    .observe_window_appearance(|window, cx| {
                        theme::follow_system(window.appearance(), cx)
                    })
                    .detach();
                let studio = cx.new(|cx| Player::new(pack, window, cx));
                if menus::in_window() {
                    let shell = menus::Shell::new(studio.into(), cx);
                    let shell = cx.new(|_| shell);
                    return cx.new(|cx| Root::new(shell, window, cx));
                }
                cx.new(|cx| Root::new(studio, window, cx))
            },
        )
        .expect("open the Drawing Studio window");
        cx.activate(true);
    });
    Ok(())
}
