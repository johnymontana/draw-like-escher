mod atlas_booklet;
mod browser_review;
mod canvas;
mod coach;
mod demo_player;
mod drills;
mod guides;
mod handedness;
mod icons;
mod keymap;
mod kit;
mod lesson_packet;
mod menus;
mod paper_screens;
mod player;
mod printing;
mod revision;
mod saved_work;
mod shortcut_preferences;
mod system_motion;
mod technique_library;
mod terrain;
mod theme;
mod tile;
mod tool_reading;
mod trouble;

use gpui::{
    AnyView, App, Bounds, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions,
    prelude::*, px, size,
};
use gpui_component::{Root, Theme, ThemeMode};
use keymap::QuitStudio;
use player::Player;
use std::borrow::Cow;
use studio_curriculum::{Pack, studio_resources};

/// The Wayland app_id and X11 WM_CLASS of every studio window. It names the Linux desktop
/// entry and icon that packaging/assemble.py installs, so that every window groups under the
/// studio and shows its icon.
pub const APP_ID: &str = "org.drawlikeescher.DrawingStudio";

/// Opens a studio window. Every window opens through here so that each carries the app id.
pub fn open_window(
    cx: &mut App,
    options: WindowOptions,
    build_content: impl FnOnce(&mut Window, &mut App) -> AnyView,
) -> anyhow::Result<WindowHandle<Root>> {
    cx.open_window(with_app_id(options), move |window, cx| {
        let view = build_content(window, cx);
        cx.new(|cx| window_root(view, window, cx))
    })
}

fn with_app_id(options: WindowOptions) -> WindowOptions {
    WindowOptions {
        app_id: Some(APP_ID.into()),
        ..options
    }
}

pub(crate) fn pilot_lookup_enabled() -> bool {
    std::env::var_os("DLE_PILOT_LOOKUP").is_some_and(|value| value == "1")
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() == Some(std::ffi::OsStr::new("--review-exchange")) {
        return browser_review::run(&args.collect::<Vec<_>>());
    }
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
        shortcut_preferences::initialize(cx);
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
        open_window(
            cx,
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Drawing Studio".into()),
                    ..Default::default()
                }),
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
                cx.new(|cx| Player::new(pack, window, cx)).into()
            },
        )
        .expect("open the Drawing Studio window");
        cx.activate(true);
    });
    Ok(())
}

/// The application root is rebuilt the same way when a restored sketchbook becomes active.
fn studio_root(pack: Pack, window: &mut Window, cx: &mut gpui::Context<Root>) -> Root {
    let studio = cx.new(|cx| Player::new(pack, window, cx));
    window_root(studio.into(), window, cx)
}

/// Every studio window mounts the platform menu and external file-drag handling together.
fn window_root(view: AnyView, window: &mut Window, cx: &mut gpui::Context<Root>) -> Root {
    let shell = menus::Shell::new(view, cx);
    Root::new(cx.new(|_| shell), window, cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_window_option_set_gains_the_app_id() {
        assert_eq!(
            with_app_id(WindowOptions::default()).app_id.as_deref(),
            Some(APP_ID)
        );
        let elsewhere = WindowOptions {
            app_id: Some("some.other.App".into()),
            ..Default::default()
        };
        assert_eq!(with_app_id(elsewhere).app_id.as_deref(), Some(APP_ID));
    }

    /// A window opened any other way would group apart from the studio on Linux and show a
    /// generic icon, so the platform call appears once, inside `open_window`.
    #[test]
    fn every_window_opens_through_the_app_id_helper() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let mut direct = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let source = std::fs::read_to_string(&path).unwrap();
            // The application code, without its test module.
            let code = source.split("#[cfg(test)]").next().unwrap();
            for line in code.lines() {
                if line.contains(".open_window(") {
                    direct.push(format!("{}: {}", path.display(), line.trim()));
                }
                if [
                    "tile.rs",
                    "terrain.rs",
                    "paper_screens.rs",
                    "guides.rs",
                    "coach.rs",
                    "revision.rs",
                    "suggestions.rs",
                    "archive.rs",
                    "printing.rs",
                ]
                .iter()
                .any(|file| path.ends_with(file))
                {
                    assert!(
                        !line.contains("open_window(") && !line.contains("remove_window("),
                        "{} is mounted in the studio shell",
                        path.display()
                    );
                }
            }
        }
        assert_eq!(
            direct,
            ["cx.open_window(with_app_id(options), move |window, cx| {"]
                .map(|line| format!("{dir}/main.rs: {line}")),
            "open windows with crate::open_window so that each carries the app id"
        );
    }
}
