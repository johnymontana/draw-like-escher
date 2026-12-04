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
mod system_motion;
mod terrain;
mod theme;
mod tile;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, rgb, size};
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
        // Text field edges and their focused edge, at 3:1 or more on the studio ground.
        let colors = Theme::global_mut(cx);
        colors.input = rgb(theme::INPUT_EDGE).into();
        colors.ring = rgb(theme::FOCUS_RING).into();
        // A focused field shows only its edge in the ring colour, without gpui-component's
        // outer ring.
        colors.focus_ring = false;
        // A field's white fill and its typed text, and the faces every window sets in.
        colors.background = rgb(theme::FIELD_FILL).into();
        colors.foreground = rgb(theme::TEXT).into();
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
