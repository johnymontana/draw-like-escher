//! Presentation preferences, keyboard controls, and a local semantic reading view.
use super::{Player, stage_name};
use crate::printing::escape_html as html;
use anyhow::{Context as _, Result};
use gpui::{prelude::*, *};
use gpui_component::Theme;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use studio_curriculum::Lesson;
use tempfile::NamedTempFile;
use url::Url;

pub(crate) trait StudioControl {
    fn studio_control(self) -> Self;
}
impl StudioControl for Stateful<Div> {
    fn studio_control(self) -> Self {
        self.tab_index(0).focus(|style| {
            style
                .border_2()
                .border_color(rgb(0x193e73))
                .bg(rgb(0xd9e9ff))
                .text_color(rgb(0x142c48))
                .underline()
        })
    }
}

const FONT_SIZES: [f32; 5] = [16., 20., 24., 28., 32.];
#[derive(Default, Deserialize, Serialize)]
struct Preferences {
    size: usize,
    reduced_motion: bool,
}

pub(super) struct Presentation {
    prefs: Preferences,
    pub(super) controls_open: bool,
    entered_fullscreen: bool,
    panel_origin: Option<FocusHandle>,
    pub(super) record_button: FocusHandle,
    pub(super) book_button: FocusHandle,
    pub(super) desk_origin: Option<FocusHandle>,
    reader: Option<NamedTempFile>,
    status: Option<String>,
}

impl Presentation {
    fn path() -> Result<PathBuf> {
        Ok(studio_library::data_directory()?.join("presentation.json"))
    }
    pub(super) fn load(cx: &mut App) -> Self {
        let mut prefs: Preferences = Self::path()
            .ok()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        prefs.size = prefs.size.min(FONT_SIZES.len() - 1);
        Theme::global_mut(cx).font_size = px(FONT_SIZES[prefs.size]);
        Self {
            prefs,
            controls_open: false,
            entered_fullscreen: false,
            panel_origin: None,
            record_button: cx.focus_handle().tab_stop(true),
            book_button: cx.focus_handle().tab_stop(true),
            desk_origin: None,
            reader: None,
            status: None,
        }
    }
    fn store(&self) -> Result<()> {
        let path = Self::path()?;
        let parent = path.parent().context("Missing preferences directory")?;
        std::fs::create_dir_all(parent)?;
        let mut tmp = NamedTempFile::new_in(parent)?;
        serde_json::to_writer(&mut tmp, &self.prefs)?;
        tmp.as_file().sync_all()?;
        tmp.persist(path)?;
        Ok(())
    }
    pub(super) fn reduced_motion(&self) -> bool {
        self.prefs.reduced_motion
    }
}

pub(super) fn reading_image(path: &Path, description: &str) -> Result<String> {
    let url = Url::from_file_path(path)
        .map_err(|_| anyhow::anyhow!("Expected an absolute local drawing path"))?;
    Ok(format!(
        "<img src=\"{}\" alt=\"{}\">",
        html(url.as_str()),
        html(description)
    ))
}

fn lesson_body(lesson: &Lesson, index: usize, hidden: bool) -> Result<String> {
    let len = lesson.steps.len() + 1;
    let mut body = format!(
        "<h1>{}</h1><p>Lesson version {}. Current stage {} of {len}.</p><nav aria-label=\"Lesson stages\"><ol>",
        html(&lesson.title),
        lesson.version,
        index + 1
    );
    for (i, step) in lesson.steps.iter().enumerate() {
        body.push_str(&format!(
            "<li><a href=\"#stage-{i}\">Stage {} · {}</a></li>",
            i + 1,
            stage_name(&step.kind)
        ));
    }
    body.push_str(&format!(
        "<li><a href=\"#stage-{}\">Stage {len} · Independent drawing</a></li></ol></nav>",
        len - 1
    ));
    for n in 0..len {
        let step = lesson.steps.get(n);
        let (name, prompt, criterion) = step
            .map(|s| {
                (
                    stage_name(&s.kind),
                    s.prompt.as_str(),
                    s.criterion.as_deref(),
                )
            })
            .unwrap_or((
                "Independent drawing",
                lesson.transfer.prompt.as_str(),
                Some(&lesson.transfer.criterion),
            ));
        body.push_str(&format!("<section aria-labelledby=\"stage-{n}\"><h2 id=\"stage-{n}\" tabindex=\"-1\">Stage {} · {name}</h2><p>{}</p>",n+1,html(prompt)));
        if let Some(c) = criterion.and_then(|id| lesson.criterion(id)) {
            body.push_str(&format!(
                "<p><strong>Check your drawing.</strong> {}</p>",
                html(&c.prompt)
            ));
        }
        if let Some(asset) = step
            .and_then(|s| s.asset.as_ref())
            .and_then(|id| lesson.asset(id))
        {
            if n == index && hidden {
                body.push_str("<p>The example is hidden in the studio.</p>");
            } else {
                body.push_str(&format!(
                    "<figure>{}<figcaption>{}</figcaption></figure>",
                    reading_image(&asset.file, &asset.description)?,
                    html(&asset.description)
                ));
            }
        }
        body.push_str("</section>");
    }
    Ok(body)
}

impl Player {
    pub(super) fn set_quiet(&mut self, quiet: bool, window: &mut Window) {
        if quiet == self.quiet {
            return;
        }
        if quiet {
            self.presentation.entered_fullscreen = !window.is_fullscreen();
            if self.presentation.entered_fullscreen {
                window.toggle_fullscreen();
            }
        } else if self.presentation.entered_fullscreen {
            if window.is_fullscreen() {
                window.toggle_fullscreen();
            }
            self.presentation.entered_fullscreen = false;
        }
        self.quiet = quiet;
        self.focus.focus(window);
    }

    fn save_preferences(&mut self, cx: &mut Context<Self>) {
        self.presentation.status = self
            .presentation
            .store()
            .err()
            .map(|err| format!("Preferences could not be saved. {err:#}"));
        Theme::global_mut(cx).font_size = px(FONT_SIZES[self.presentation.prefs.size]);
        cx.refresh_windows();
        cx.notify();
    }
    fn font(&mut self, direction: isize, cx: &mut Context<Self>) {
        self.presentation.prefs.size = self
            .presentation
            .prefs
            .size
            .saturating_add_signed(direction)
            .min(FONT_SIZES.len() - 1);
        self.save_preferences(cx);
    }
    fn motion(&mut self, cx: &mut Context<Self>) {
        self.playback.take();
        self.presentation.prefs.reduced_motion = !self.presentation.prefs.reduced_motion;
        self.save_preferences(cx);
    }
    fn open_reader(&mut self, cx: &mut Context<Self>) {
        self.playback.take();
        let result: Result<()> = (|| {
            let (title, body, fragment) = if self.desk.screen.is_some() {
                let (title, body) = self.desk_reading_view()?;
                (title, body, String::new())
            } else {
                let lesson = self
                    .browser
                    .as_ref()
                    .map(|b| &self.pack.lessons[b.selected])
                    .unwrap_or_else(|| self.lesson());
                let stage = if self.browser.is_some() {
                    0
                } else {
                    self.stage
                };
                (
                    lesson.title.clone(),
                    lesson_body(lesson, stage, self.hidden)?,
                    format!("stage-{stage}"),
                )
            };
            let mut file = tempfile::Builder::new()
                .prefix("drawing-studio-reading-")
                .suffix(".html")
                .tempfile()?;
            write!(
                file,
                r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src file:; style-src 'unsafe-inline'"><title>{}</title><style>body{{max-width:52rem;margin:2rem auto;padding:0 1rem;font:1.15rem/1.55 system-ui,sans-serif;color:#192c23;background:#fff}}h1,h2{{font-family:Georgia,serif}}img{{display:block;max-width:100%;max-height:27rem}}a:focus-visible{{outline:3px solid #124272}}section{{margin:2.5em 0}}</style></head><body><a href="#instructions">Studio keyboard instructions</a><main>{body}</main><aside aria-labelledby="instructions"><h2 id="instructions">Studio keyboard instructions</h2><p>Return to the Drawing Studio window. Tab and Shift–Tab move between controls. Enter or Space activates a focused button. On the lesson, Left and Right change stages, H hides and reveals the example, and R opens a quiet full-screen reference. Escape returns to drawing. Press S to record a page, enter a notebook and page number, and press Control–Enter on Linux or Command–Enter on Mac to save. B opens your sketchbook. F2 opens display controls for type size and reduced motion. F1 opens a fresh reading view.</p></aside></body></html>"##,
                html(&title)
            )?;
            file.flush()?;
            let mut url = Url::from_file_path(file.path())
                .map_err(|_| anyhow::anyhow!("Could not create local reading URL"))?;
            if !fragment.is_empty() {
                url.set_fragment(Some(&fragment));
            }
            cx.open_url(url.as_str());
            self.presentation.reader = Some(file);
            Ok(())
        })();
        self.presentation.status = result
            .err()
            .map(|err| format!("Reading view unavailable. {err:#}"));
        if self.presentation.status.is_some() {
            self.presentation.controls_open = true;
        }
        cx.notify();
    }
    pub(super) fn presentation_key(
        &mut self,
        k: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let command = k.modifiers.control || k.modifiers.platform;
        match (command, k.key.as_str()) {
            (true, "+" | "=") => self.font(1, cx),
            (true, "-") => self.font(-1, cx),
            (true, "0") => {
                self.presentation.prefs.size = 0;
                self.save_preferences(cx);
            }
            (false, "f1") => self.open_reader(cx),
            (false, "f2") => self.toggle_presentation(window, cx),
            (false, "escape") if self.presentation.controls_open => {
                self.toggle_presentation(window, cx)
            }
            (false, "pagedown" | "pageup") if self.browser.is_none() => {
                let scroll = if self.desk.screen.is_some() {
                    &self.desk.scroll
                } else {
                    &self.scroll
                };
                let mut offset = scroll.offset();
                let delta = window.viewport_size().height * 0.68;
                offset.y = if k.key == "pageup" {
                    offset.y + delta
                } else {
                    offset.y - delta
                };
                scroll.set_offset(offset);
                cx.notify();
            }
            _ => return false,
        }
        true
    }
    fn toggle_presentation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.presentation.controls_open = !self.presentation.controls_open;
        if self.presentation.controls_open {
            self.presentation.panel_origin = window.focused(cx);
            self.focus.focus(window);
            window.on_next_frame(|win, _| win.focus_next());
        } else {
            self.presentation
                .panel_origin
                .take()
                .unwrap_or_else(|| self.focus.clone())
                .focus(window);
        }
        cx.notify();
    }
    pub(super) fn display_toggle(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.display_link("display-options", "Display · F2")
            .on_click(cx.listener(|this, _, win, cx| this.toggle_presentation(win, cx)))
    }
    fn display_link(&self, id: &'static str, label: impl Into<SharedString>) -> Stateful<Div> {
        div()
            .id(id)
            .studio_control()
            .border_1()
            .border_color(rgb(super::RULE))
            .rounded_md()
            .px_2()
            .py_1()
            .text_sm()
            .cursor_pointer()
            .child(label.into())
    }
    pub(super) fn display_controls(&self, cx: &mut Context<Self>) -> Div {
        let i = self.presentation.prefs.size;
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(rgb(super::RULE))
            .child(format!("Text {}%", (100. * FONT_SIZES[i] / 16.) as u32))
            .when(i > 0, |row| {
                row.child(
                    self.display_link("smaller-type", "Smaller type")
                        .on_click(cx.listener(|this, _, _, cx| this.font(-1, cx))),
                )
            })
            .when(i + 1 < FONT_SIZES.len(), |row| {
                row.child(
                    self.display_link("larger-type", "Larger type")
                        .on_click(cx.listener(|this, _, _, cx| this.font(1, cx))),
                )
            })
            .child(
                self.display_link(
                    "reduced-motion",
                    if self.presentation.reduced_motion() {
                        "Reduced motion on"
                    } else {
                        "Reduced motion off"
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| this.motion(cx))),
            )
            .child(
                self.display_link("reader", "Screen-reader view · F1")
                    .on_click(cx.listener(|this, _, _, cx| this.open_reader(cx))),
            )
            .when_some(self.presentation.status.clone(), |row, msg| row.child(msg))
    }
}
