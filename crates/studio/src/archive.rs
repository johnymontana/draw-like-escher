//! Local sketchbook backup, restore and startup selection.
use super::super::Player;
use crate::player::accessibility::{WindowKeys, heading, status, words};
use crate::theme::rgb;
use anyhow::{Result, ensure};
use gpui::{prelude::*, *};
use gpui_component::{Root, input::InputState};
use std::path::PathBuf;
use studio_curriculum::{Pack, studio_resources};
use studio_library::Library;

pub(super) async fn open_selected_library() -> Result<Library> {
    Library::open_selected().await
}

struct Archives {
    player: WeakEntity<Player>,
    main_window: AnyWindowHandle,
    source: Option<Library>,
    zip: Entity<InputState>,
    directory: Entity<InputState>,
    restored: Option<PathBuf>,
    busy: bool,
    status: String,
    focus: FocusHandle,
    keys: WindowKeys,
}

impl Player {
    pub(in crate::player) fn open_archive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let owner = cx.entity().downgrade();
        let main_window = window.window_handle();
        let library = self.desk.library.clone();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(690.), px(555.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Sketchbook archives".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        if let Err(error) = crate::open_window(cx, options, move |window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            let archive = cx.new(|cx| Archives {
                source: library,
                player: owner,
                main_window,
                zip: cx.new(|cx| {
                    InputState::new(window, cx).placeholder("Absolute path to a ZIP file")
                }),
                directory: cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder("Absolute path to a new or empty folder")
                }),
                restored: None,
                busy: false,
                status: String::new(),
                focus,
                keys: WindowKeys::default(),
            });
            cx.new(|cx| Root::new(archive, window, cx))
        }) {
            self.desk.message = Some(format!("Could not open sketchbook archives. {error}"));
            cx.notify();
        }
    }
}

fn button(keys: &WindowKeys, label: &'static str, cx: &mut App) -> Stateful<Div> {
    keys.control(label, label, cx)
        .px(crate::theme::CHIP_PAD_X)
        .py(crate::theme::CHIP_PAD_Y)
        .border_1()
        .border_color(rgb(crate::theme::BORDER_ARCHIVE))
        .rounded(crate::theme::RADIUS_CONTROL)
        .cursor_pointer()
        .child(label)
}

impl Archives {
    fn pick(&mut self, folder: bool, window: &mut Window, cx: &mut Context<Self>) {
        let field = if folder {
            self.directory.clone()
        } else {
            self.zip.clone()
        };
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| match picker.await {
            Ok(Ok(Some(paths))) if !paths.is_empty() => {
                let _ = cx.update(|win, cx| {
                    field.update(cx, |field, cx| {
                        field.set_value(paths[0].display().to_string(), win, cx)
                    })
                });
            }
            Ok(Ok(_)) => {}
            _ => {
                let _ = this.update(cx, |this, cx| {
                    this.status = "Type the absolute path in the field.".into();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn pick_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let field = self.zip.clone();
        let base = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"));
        let picker = cx.prompt_for_new_path(&base, Some("sketchbook.zip"));
        cx.spawn_in(window, async move |this, cx| match picker.await {
            Ok(Ok(Some(path))) => {
                let _ = cx.update(|win, cx| {
                    field.update(cx, |field, cx| {
                        field.set_value(path.display().to_string(), win, cx)
                    })
                });
            }
            Ok(Ok(None)) => {}
            _ => {
                let _ = this.update(cx, |this, cx| {
                    this.status = "Type a new absolute ZIP path in the field.".into();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn process(&mut self, exporting: bool, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let zip = PathBuf::from(self.zip.read(cx).value().trim());
        let dir = PathBuf::from(self.directory.read(cx).value().trim());
        if !zip.is_absolute() || (!exporting && !dir.is_absolute()) {
            self.status =
                "Enter absolute paths for the archive and its restore destination.".into();
            cx.notify();
            return;
        }
        let source = self.source.clone();
        self.busy = true;
        self.status = if exporting {
            "Writing the archive…"
        } else {
            "Checking and restoring the archive…"
        }
        .into();
        cx.spawn(async move |this,cx| {
            let result: Result<()> = if exporting {
                match source {
                    Some(lib) => lib.export_archive(zip.clone()).await,
                    None => Err(anyhow::anyhow!("Open the source sketchbook before exporting")),
                }
            } else { Library::restore_archive(zip.clone(), dir.clone()).await };
            let _ = this.update(cx,|this,cx| {
                this.busy=false;
                this.status = match result {
                    Ok(()) if exporting => format!("Backup saved in {}", zip.display()),
                    Ok(()) => {
                        this.restored=Some(dir.clone());
                        format!("Restored to {}. You can open it now or keep working in the current sketchbook.", dir.display())
                    }
                    Err(error) => crate::trouble::plain(&error),
                };
                cx.notify();
            });
        }).detach();
        cx.notify();
    }

    fn activate(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.restored.clone() else {
            return;
        };
        if self.busy {
            return;
        }
        let may_switch = self
            .player
            .read_with(cx, |p, _| !p.desk.saving && p.desk.draft.is_none())
            .unwrap_or(false);
        if !may_switch {
            self.status = "Finish the open drawing before switching sketchbooks.".into();
            cx.notify();
            return;
        }
        self.busy = true;
        let main = self.main_window;
        let player = self.player.clone();
        cx.spawn(async move |this,cx| {
            let select: Result<()> = async {
                let pack = Pack::load(studio_resources()?)?;
                let library = Library::open(path).await?;
                library.select_for_startup().await?;
                library.close().await?;
                main.update(cx, move |_, win,cx| -> Result<()> {
                    ensure!(player.read_with(cx, |p,_| !p.desk.saving && p.desk.draft.is_none())?,
                        "The restored sketchbook will open on the next launch. Finish your current drawing first.");
                    win.replace_root(cx, move |win,cx| {
                        let studio=cx.new(|cx| Player::new(pack,win,cx));
                        Root::new(studio,win,cx)
                    });
                    win.activate_window();
                    Ok(())
                })??;
                Ok(())
            }.await;
            let _ = this.update(cx,|this,cx| {
                this.busy=false;
                match select {
                    Ok(()) => {this.source=None;this.restored=None;this.status="The restored sketchbook is open and selected for the next launch.".into();}
                    Err(err)=>this.status=crate::trouble::plain(&err),
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }
}

impl Render for Archives {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.keys.frame("archives", &self.focus, None).size_full().bg(rgb(crate::theme::SURFACE_ARCHIVE)).text_color(rgb(crate::theme::TEXT_ARCHIVE)).p(crate::theme::WINDOW_PAD_WIDE)
            .flex().flex_col().gap(crate::theme::GAP_BLOCK)
            .child(heading("archives-title", 1, "Sketchbook archives").font_family(crate::theme::DISPLAY_FAMILY).text_3xl())
            .child(words("archives-intro", "A backup includes your studies, page photos, reader notes, and editions."))
            .child(words("archive-file", "Archive file"))
            .child(self.keys.field(&self.zip, "Archive file", cx))
            .child(div().flex().flex_wrap().gap(crate::theme::GAP_ROW)
                .child(button(&self.keys, "Choose new ZIP", cx).on_click(cx.listener(|this,_,win,cx| this.pick_new(win,cx))))
                .child(button(&self.keys, "Choose existing ZIP", cx).on_click(cx.listener(|this,_,win,cx|this.pick(false,win,cx))))
                .when(self.source.is_some(), |row|row.child(button(&self.keys, "Export backup", cx).on_click(cx.listener(|this,_,_,cx|this.process(true,cx))))))
            .child(words("restore-destination", "Restore destination"))
            .child(self.keys.field(&self.directory, "Restore destination", cx))
            .child(div().flex().flex_wrap().gap(crate::theme::GAP_ROW)
                .child(button(&self.keys, "Choose folder", cx).on_click(cx.listener(|this,_,win,cx|this.pick(true,win,cx))))
                .child(button(&self.keys, "Restore backup", cx).on_click(cx.listener(|this,_,_,cx|this.process(false,cx))))
                .when(self.restored.is_some(), |row|row.child(button(&self.keys, "Open restored library", cx).on_click(cx.listener(|this,_,_,cx|this.activate(cx))))))
            .child(div().text_sm().child(status("archive-status", self.status.clone())))
            .child(div().flex_1())
            .child(div().child(button(&self.keys, "Use original library on next launch", cx).on_click(cx.listener(|this,_,_,cx| {
                if this.busy {return}
                this.status=match Library::use_original_on_startup() {
                    Ok(())=>"Original sketchbook selected. Quit and reopen Drawing Studio to use it.".into(),
                    Err(err)=>crate::trouble::plain(&err),
                };
                cx.notify();
            }))))
    }
}
