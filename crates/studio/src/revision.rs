use crate::player::accessibility::{StudioControl, WindowKeys, heading, status, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::input::InputState;
use std::path::PathBuf;
use studio_coach::{Cancel, ImageRole, Request, Review};
use studio_library::{Attempt, Library, RevisionNote, Uuid};

pub(crate) type Study = (Attempt, Option<PathBuf>);

pub(crate) struct Pair {
    pub(crate) earlier: Study,
    pub(crate) later: Study,
    pub(crate) titles: (String, String),
    /// A guided revision is meaningful only when both attempts practise the same skill.
    pub(crate) skill: Option<String>,
}

pub(crate) fn stage(
    pair: Pair,
    library: Library,
    keys: WindowKeys,
    reduced_motion: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Comparison> {
    let view = cx.new(|cx| Comparison {
        pair,
        library,
        reflection: cx.new(|cx| InputState::new(window, cx)),
        edge: None,
        manifest: cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(std::env::var("DLE_VISION_PACK").unwrap_or_default())
        }),
        result: None,
        kept: Vec::new(),
        pending: None,
        saving: false,
        message: String::new(),
        focus: cx.focus_handle(),
        mode: Mode::initial(reduced_motion),
        split: 50,
        opacity: 50,
        later_visible: false,
        bounds: Default::default(),
        loading_pages: false,
        keys,
    });
    view.update(cx, |view, cx| {
        view.load_pages(cx);
        view.history(cx);
    });
    view
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Split,
    Onion,
    Blink,
}

impl Mode {
    const ALL: [Self; 3] = [Self::Split, Self::Onion, Self::Blink];
    fn initial(reduced_motion: bool) -> Self {
        if reduced_motion {
            Self::Blink
        } else {
            Self::Split
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Split => "Split",
            Self::Onion => "Onion skin",
            Self::Blink => "Blink",
        }
    }
    fn next(self) -> Self {
        match self {
            Self::Split => Self::Onion,
            Self::Onion => Self::Blink,
            Self::Blink => Self::Split,
        }
    }
}

struct EdgePad {
    size: (u32, u32),
    bounds: crate::canvas::CachedBounds,
    selected: Option<(u8, u8)>,
}

fn edge_observation(x: u8, y: u8) -> String {
    format!(
        "I marked a changed edge on the later drawing, {x}% from the left and {y}% from the top."
    )
}

const OBSERVATIONS: [&str; 4] = [
    "The outline changed",
    "The space between edges changed",
    "The light and dark changed",
    "I can’t tell yet",
];

pub(crate) struct Comparison {
    pair: Pair,
    mode: Mode,
    split: u8,
    opacity: u8,
    later_visible: bool,
    bounds: crate::canvas::CachedBounds,
    loading_pages: bool,
    library: Library,
    reflection: Entity<InputState>,
    edge: Option<EdgePad>,
    manifest: Entity<InputState>,
    result: Option<RevisionNote>,
    kept: Vec<RevisionNote>,
    pending: Option<Cancel>,
    saving: bool,
    message: String,
    focus: FocusHandle,
    keys: WindowKeys,
}

impl Focusable for Comparison {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for Comparison {
    fn drop(&mut self) {
        if let Some(signal) = &self.pending {
            signal.cancel();
        }
    }
}

impl Comparison {
    /// A Flat file grid loads only thumbnails. Resolve the two originals (or their
    /// straightened derivatives) off the UI thread after the stage has opened.
    fn load_pages(&mut self, cx: &mut Context<Self>) {
        let needed = |page: &Study| {
            page.0
                .media
                .clone()
                .filter(|_| page.1.is_none())
                .map(|m| (page.0.id, m))
        };
        let earlier = needed(&self.pair.earlier);
        let later = needed(&self.pair.later);
        if earlier.is_none() && later.is_none() {
            return;
        }
        self.loading_pages = true;
        let library = self.library.clone();
        cx.spawn(async move |this, cx| {
            let earlier = match earlier {
                Some((id, media)) => library.drawing_display_path(id, media).await.ok(),
                None => None,
            };
            let later = match later {
                Some((id, media)) => library.drawing_display_path(id, media).await.ok(),
                None => None,
            };
            let _ = this.update(cx, |view, cx| {
                if earlier.is_some() {
                    view.pair.earlier.1 = earlier;
                }
                if later.is_some() {
                    view.pair.later.1 = later;
                }
                view.loading_pages = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn history(&mut self, cx: &mut Context<Self>) {
        let (first, second) = (self.pair.earlier.0.id, self.pair.later.0.id);
        let library = self.library.clone();
        cx.spawn(async move |this, cx| {
            let history = library.revision_notes(first, second).await;
            let _ = this.update(cx, |view, cx| {
                match history {
                    Ok(notes) => {
                        for note in notes {
                            if !view.kept.iter().any(|r| r.id == note.id) {
                                view.kept.push(note);
                            }
                        }
                    }
                    Err(e) => {
                        view.message = format!("Could not read the notes for these studies. {e}")
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn reveal(&mut self, cx: &mut Context<Self>) {
        let reflection = self.reflection.read(cx).value().trim().to_owned();
        if reflection.is_empty() {
            self.message =
                "Choose an observation, mark an edge or write what you notice before revealing."
                    .into();
        } else {
            self.message.clear();
            let later = &self.pair.later.0;
            self.result = Some(RevisionNote {
                id: Uuid::new_v4(),
                earlier: self.pair.earlier.0.id,
                later: later.id,
                skill: later.skill_id.clone(),
                criterion_key: format!(
                    "{}/{}/{}",
                    later.lesson_id, later.version, later.criterion_id
                ),
                reflection,
                comparison: format!(
                    "{} Locate the same feature on each page. Trace it with a finger and describe one difference you can point to, or record that the difference is unclear.",
                    later.criterion_prompt
                ),
                model: None,
                model_artifacts: None,
            });
        }
        cx.notify();
    }

    fn set_answer(&mut self, answer: String, win: &mut Window, cx: &mut Context<Self>) {
        self.reflection
            .update(cx, |input, cx| input.set_value(answer, win, cx));
        self.message.clear();
        cx.notify();
    }

    fn edge_pad(&self, window: &Window, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let pad = self.edge.as_ref()?;
        let photo = self.pair.later.1.as_ref()?;
        let rem = f32::from(window.rem_size());
        let available =
            (crate::player::framed_room_width(window) - 2. * crate::theme::WINDOW_PAD.0 * rem - 4.)
                .max(1.);
        let scale = (available / pad.size.0 as f32)
            .min(f32::from(window.viewport_size().height) * 0.38 / pad.size.1 as f32);
        let bounds = pad.bounds.clone();
        let selected = pad
            .selected
            .filter(|&(x, y)| self.reflection.read(cx).value().as_ref() == edge_observation(x, y));
        Some(
            div()
                .id("mark-later-page")
                .relative()
                .w(px(pad.size.0 as f32 * scale))
                .h(px(pad.size.1 as f32 * scale))
                .cursor(CursorStyle::Crosshair)
                .child(
                    img(photo.clone())
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                )
                .child(
                    canvas(move |rect, _, _| bounds.record(rect), |_, _, _, _| {})
                        .absolute()
                        .size_full(),
                )
                .when_some(selected, |el, (x, y)| {
                    el.child(
                        div()
                            .absolute()
                            .left(relative(f32::from(x) / 100.))
                            .top(relative(f32::from(y) / 100.))
                            .w(crate::theme::GAP_BLOCK)
                            .h(crate::theme::GAP_BLOCK)
                            .border_2()
                            .border_color(rgb(crate::theme::LEARNER))
                            .rounded_full(),
                    )
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, win, cx| {
                        let Some(pad) = &mut this.edge else { return };
                        let Some(rect) = pad.bounds.get() else { return };
                        let x = (((event.position.x - rect.left()) / rect.size.width) * 100.)
                            .round()
                            .clamp(0., 100.) as u8;
                        let y = (((event.position.y - rect.top()) / rect.size.height) * 100.)
                            .round()
                            .clamp(0., 100.) as u8;
                        pad.selected = Some((x, y));
                        this.set_answer(edge_observation(x, y), win, cx);
                    }),
                ),
        )
    }

    fn answer_form(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let current = self.reflection.read(cx).value();
        let choices = div()
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_ROW)
            .children(OBSERVATIONS.into_iter().map(|label| {
                action(&self.keys, label, cx)
                    .studio_pressed(current.as_ref() == label)
                    .when(current.as_ref() == label, |el| el.studio_selected())
                    .on_click(cx.listener(move |this, _, win, cx| {
                        this.edge = None;
                        this.set_answer(label.into(), win, cx);
                    }))
            }));
        let mut form = div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .child(
                heading(
                    "observation-prompt",
                    2,
                    "What changed between your drawings?",
                )
                .text_xl(),
            )
            .child(choices);
        if let Some(path) = self.pair.later.1.clone() {
            form=form.child(action(&self.keys,"Mark a changed edge",cx)
                .studio_pressed(self.edge.is_some()).on_click(cx.listener(move|this,_,_,cx|{
                    if this.edge.is_some(){this.edge=None;} else {
                        match image::image_dimensions(&path){
                            Ok((w,h)) if w>0 && h>0 => this.edge=Some(EdgePad{size:(w,h),bounds:Default::default(),selected:None}),
                            _ => this.message="Could not open the later photo for marking. Choose an observation or write one.".into()
                        }
                    }
                    cx.notify();
                })));
        }
        if let Some(pad) = self.edge_pad(window, cx) {
            form = form
                .child(words(
                    "mark-edge-help",
                    "Tap the changed edge on the later drawing.",
                ))
                .child(pad);
        }
        form.child(words(
            "write-answer",
            "Your observation · edit or write your own",
        ))
        .child(self.keys.field(&self.reflection, "Your observation", cx))
        .child(
            action(&self.keys, "Reveal comparison", cx)
                .on_click(cx.listener(|view, _, _, cx| view.reveal(cx))),
        )
    }

    fn model(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() || self.saving {
            return;
        }
        let (Some((reference, drawing)), Some(note)) = (
            self.pair.earlier.1.as_ref().zip(self.pair.later.1.as_ref()),
            self.result.as_ref(),
        ) else {
            return;
        };
        let path = self.manifest.read(cx).value();
        if path.trim().is_empty() {
            self.message = "Choose the local coach model file to compare the photographs.".into();
            cx.notify();
            return;
        }
        let request = Request {
            manifest: path.trim().into(),
            drawing: drawing.clone(),
            reference: Some(reference.clone()),
            role: ImageRole::EarlierStudy,
            criterion: self.pair.later.0.criterion_prompt.clone(),
            intent: note.reflection.clone(),
        };
        let cancel = Cancel::default();
        self.pending = Some(cancel.clone());
        self.message = "Comparing the two photographs on this computer…".into();
        let task = cx
            .background_executor()
            .spawn(async move { studio_coach::review(&request, &cancel) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.pending = None;
                match result {
                    Ok(Review::Feedback {
                        advice,
                        model,
                        weights_hash,
                        projector_hash,
                    }) => {
                        if let Some(note) = &mut view.result {
                            note.comparison = format!(
                                "{}\n{}\n{}",
                                advice.observation, advice.experiment, advice.check
                            );
                            note.model = Some(model);
                            note.model_artifacts = Some([weights_hash, projector_hash]);
                        }
                        view.message =
                            "Check the suggested change against both pages before keeping it."
                                .into();
                    }
                    Ok(Review::ClearerView(reason) | Review::AuthoredCheck(reason)) => {
                        view.message = reason
                    }
                    Err(e) => view.message = format!("Local comparison ended. {e}"),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn keep(&mut self, cx: &mut Context<Self>) {
        let Some(note) = self.result.clone() else {
            return;
        };
        if self.pending.is_some() || self.saving {
            return;
        }
        self.saving = true;
        let library = self.library.clone();
        cx.spawn(async move |this, cx| {
            let result = library.keep_revision_note(note.clone()).await;
            let _ = this.update(cx, |view, cx| {
                view.saving = false;
                match result {
                    Ok(()) => {
                        if !view.kept.iter().any(|r| r.id == note.id) {
                            view.kept.push(note);
                        }
                        view.result = None;
                        view.message = "Saved with these two studies.".into();
                    }
                    Err(e) => view.message = format!("Could not save the comparison. {e}"),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

fn action(keys: &WindowKeys, label: &'static str, cx: &mut App) -> Stateful<Div> {
    keys.control(label, label, cx)
        .px(crate::theme::CONTROL_PAD_X)
        .py(crate::theme::CONTROL_PAD_Y)
        .rounded(crate::theme::RADIUS_CONTROL)
        .border_1()
        .border_color(rgb(crate::theme::BORDER_REVIEW))
        .cursor_pointer()
        .child(label)
}
fn paper_page(study: &Study, title: &str) -> Stateful<Div> {
    let mut page = div()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .map(crate::theme::sheet)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(crate::theme::GAP_ROW)
        .p(crate::theme::CARD_PAD);
    if let Some(path) = &study.1 {
        page = page.child(img(path.clone()).size_full().object_fit(ObjectFit::Contain));
    } else {
        let reference = study
            .0
            .paper_page
            .as_deref()
            .filter(|page| !page.trim().is_empty())
            .map(|page| format!("Page {page}"))
            .unwrap_or_else(|| "Unnumbered page".to_owned());
        page = page
            .child(div().text_sm().child(if study.0.media.is_some() {
                "Photo unavailable"
            } else {
                "Paper drawing"
            }))
            .child(
                div()
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_3xl()
                    .child(reference),
            );
    }
    page.id(SharedString::from(study.0.id.to_string()))
        .role(Role::Group)
        .aria_label(title.to_owned())
}

fn note_heading(note: &RevisionNote) -> &'static str {
    if note.model.is_some() {
        "Experimental comparison by the local coach"
    } else {
        "Authored paper comparison"
    }
}

fn note_reading(note: &RevisionNote) -> String {
    use crate::printing::escape_html as html;
    format!(
        "<p>Your observation · {}</p><h3>{}</h3><p>{}</p>",
        html(&note.reflection),
        note_heading(note),
        html(&note.comparison)
    )
}

fn note_view(note: &RevisionNote) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(crate::theme::GAP_TIGHT)
        .child(
            div()
                .italic()
                .child(format!("Your observation · {}", note.reflection)),
        )
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(note_heading(note)),
        )
        .child(note.comparison.clone())
}
impl Comparison {
    fn has_photos(&self) -> bool {
        self.pair.earlier.1.is_some() && self.pair.later.1.is_some()
    }

    pub(crate) fn reading_view(&self, cx: &App) -> String {
        use crate::printing::escape_html as html;
        let mut body = String::from("<h1>Light table</h1>");
        for (label, title, (attempt, file)) in [
            ("Earlier", &self.pair.titles.0, &self.pair.earlier),
            ("Later", &self.pair.titles.1, &self.pair.later),
        ] {
            let medium = match (attempt.media.is_some(), file.is_some(), self.loading_pages) {
                (_, true, _) => "Photo",
                (true, false, true) => "Opening photo…",
                (true, false, false) => "Photo unavailable",
                (false, false, _) => "Paper drawing",
            };
            body.push_str(&format!(
                "<h2>{label}</h2><p>{} · {medium}</p>",
                html(title)
            ));
            if let Some(path) = file
                && let Ok(image) = crate::player::accessibility::reading_image(
                    path,
                    &format!("{label} drawing. {title}"),
                )
            {
                body.push_str(&image);
            }
        }
        if self.has_photos() {
            body.push_str(&format!(
                "<p>{} · {}. M changes view. Left and Right adjust the comparison.</p>",
                self.mode.label(),
                self.readout()
            ));
        } else if !self.loading_pages {
            body.push_str("<p>Earlier and later sheets are shown side by side.</p>");
        }
        if let Some(skill) = &self.pair.skill {
            body.push_str(&format!("<p>Both practise {}.</p>", html(skill)));
            if let Some(note) = &self.result {
                body.push_str(&note_reading(note));
                if self.pending.is_some() {
                    body.push_str("<p>Cancel image comparison in the studio.</p>");
                } else if self.saving {
                    body.push_str("<p>Saving note…</p>");
                } else {
                    body.push_str("<p>Keep this note or Dismiss in the studio.</p>");
                    if self.has_photos() && note.model.is_none() {
                        body.push_str(
                            "<p>You can also compare photographs with a local model.</p>",
                        );
                    }
                }
            } else {
                body.push_str("<h2>What changed between your drawings?</h2><ul>");
                for choice in OBSERVATIONS {
                    body.push_str(&format!("<li>{choice}</li>"));
                }
                body.push_str("</ul>");
                if self.pair.later.1.is_some() {
                    body.push_str(
                        "<p>Mark a changed edge on the later photo or write an observation.</p>",
                    );
                }
                let observation = self.reflection.read(cx).value();
                if !observation.trim().is_empty() {
                    body.push_str(&format!("<p>Your observation · {}</p>", html(&observation)));
                }
                body.push_str("<p>Choose an observation or write your own, then choose Reveal comparison in the studio.</p>");
            }
        }
        if !self.message.is_empty() {
            body.push_str(&format!("<p>{}</p>", html(&self.message)));
        }
        if !self.kept.is_empty() {
            body.push_str("<h2>Kept notes for these studies</h2>");
            for note in &self.kept {
                body.push_str(&note_reading(note));
            }
        }
        body.push_str("<p>Escape returns to the selected sheets.</p>");
        body
    }

    fn adjust(&mut self, direction: i8) {
        let adjust = |value: u8| (i16::from(value) + 5 * i16::from(direction)).clamp(0, 100) as u8;
        match self.mode {
            Mode::Split => self.split = adjust(self.split),
            Mode::Onion => self.opacity = adjust(self.opacity),
            Mode::Blink => self.later_visible = direction > 0,
        }
    }

    fn set_from_pointer(&mut self, position: Point<Pixels>) {
        let Some(bounds) = self.bounds.get() else {
            return;
        };
        let fraction = (position.x - bounds.left()) / bounds.size.width.max(px(1.));
        let value = (fraction.clamp(0., 1.) * 100.).round() as u8;
        match self.mode {
            Mode::Split => self.split = value,
            Mode::Onion => self.opacity = value,
            Mode::Blink => self.later_visible = fraction >= 0.5,
        }
    }

    fn plates(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let height = (f32::from(window.viewport_size().height) * 0.53).clamp(160., 770.);
        let stage = div()
            .id("light-table-plates")
            .relative()
            .w_full()
            .h(px(height))
            .overflow_hidden()
            .bg(rgb(crate::theme::SURFACE_PAGE_PHOTO));
        if self.loading_pages {
            return stage
                .flex()
                .items_center()
                .justify_center()
                .child(status("loading-sheets", "Opening the selected pages…"));
        }
        let (Some(a), Some(b)) = (&self.pair.earlier.1, &self.pair.later.1) else {
            return stage
                .flex()
                .gap(crate::theme::GAP_ROW)
                .child(paper_page(&self.pair.earlier, &self.pair.titles.0))
                .child(paper_page(&self.pair.later, &self.pair.titles.1));
        };
        let width = (crate::player::framed_room_width(window)
            - 2. * crate::theme::WINDOW_PAD.0 * f32::from(window.rem_size())
            - 4.)
            .max(1.);
        let photo = |path: &PathBuf| {
            img(path.clone())
                .absolute()
                .top_0()
                .left_0()
                .w(px(width))
                .h(px(height))
                .object_fit(ObjectFit::Contain)
        };
        let stage = match self.mode {
            Mode::Split => stage
                .child(photo(b))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .h_full()
                        .w(relative(f32::from(self.split) / 100.))
                        .overflow_hidden()
                        .bg(rgb(crate::theme::SURFACE_PAGE_PHOTO))
                        .child(photo(a)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left(relative(f32::from(self.split) / 100.))
                        .h_full()
                        .border_l_2()
                        .border_color(rgb(crate::theme::SHEET_EDGE)),
                ),
            Mode::Onion => stage
                .child(photo(a))
                .child(photo(b).opacity(f32::from(self.opacity) / 100.)),
            Mode::Blink => stage.child(photo(if self.later_visible { b } else { a })),
        };
        stage
            .role(Role::Image)
            .aria_label(format!(
                "{} comparison. {}",
                self.mode.label(),
                self.readout()
            ))
            .child(crate::canvas::overlay(self.bounds.clone(), |_, _| {}))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, event: &MouseDownEvent, window, cx| {
                    view.focus.focus(window, cx);
                    view.set_from_pointer(event.position);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|view, event: &MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    view.set_from_pointer(event.position);
                    cx.notify();
                }
            }))
    }

    fn readout(&self) -> String {
        match self.mode {
            Mode::Split => format!("Earlier drawing on the left · {}% of the plate", self.split),
            Mode::Onion => format!("Later drawing at {}% opacity", self.opacity),
            Mode::Blink => format!(
                "Showing the {} drawing",
                if self.later_visible {
                    "later"
                } else {
                    "earlier"
                }
            ),
        }
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .children(Mode::ALL.map(|mode| {
                action(&self.keys, mode.label(), cx)
                    .studio_pressed(self.mode == mode)
                    .when(self.mode == mode, |button| {
                        button
                            .bg(rgb(crate::theme::SELECTED))
                            .text_color(rgb(crate::theme::ON_SELECTED))
                    })
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.mode = mode;
                        cx.notify();
                    }))
            }))
            .child(status("light-table-setting", self.readout()))
    }
}

impl crate::tool_reading::ReadableTool for Comparison {
    fn reading(&self, cx: &App) -> crate::tool_reading::ToolReading {
        crate::tool_reading::ToolReading {
            title: "Light table".into(),
            body: self.reading_view(cx),
        }
    }
}

impl Render for Comparison {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut body = div().w_full()
            .p(crate::theme::WINDOW_PAD)
            .flex().flex_col().gap(crate::theme::GAP_BLOCK)
            .child(heading("compare-title", 1, "Light table").text_3xl().font_family(crate::theme::DISPLAY_FAMILY))
            .child(div().flex().gap(crate::theme::GAP_BLOCK).children([
                ("Earlier", &self.pair.titles.0), ("Later", &self.pair.titles.1)
            ].into_iter().map(|(label, title)| div().min_w_0().flex_1()
                .child(div().font_weight(FontWeight::BOLD).child(label)).child(title.clone()))))
            .when(self.has_photos(), |body| body.child(self.toolbar(cx)))
            .child(self.plates(window, cx))
            .when(self.has_photos(), |body| body.child(words("light-table-keys", "M changes view. Left and Right move the divider, change opacity or switch drawings.")));
        if let Some(skill) = &self.pair.skill {
            body = body.child(words("compare-skill", format!("Both practise {skill}")));
            if let Some(note) = &self.result {
                body = body.child(note_view(note));
                if self.pending.is_some() {
                    body = body.child(action(&self.keys, "Cancel image comparison", cx).on_click(
                        cx.listener(|view, _, _, _| {
                            if let Some(c) = &view.pending {
                                c.cancel();
                            }
                        }),
                    ));
                } else if !self.saving {
                    if self.pair.earlier.1.is_some()
                        && self.pair.later.1.is_some()
                        && note.model.is_none()
                    {
                        body = body
                            .child("Local coach model (optional)")
                            .child(self.keys.field(
                                &self.manifest,
                                "Local coach model (optional)",
                                cx,
                            ))
                            .child(
                                action(&self.keys, "Compare photographs with local model", cx)
                                    .on_click(cx.listener(|view, _, _, cx| view.model(cx))),
                            );
                    }
                    body = body.child(
                        div()
                            .flex()
                            .gap(crate::theme::GAP_ROW)
                            .child(
                                action(&self.keys, "Keep this note", cx)
                                    .on_click(cx.listener(|view, _, _, cx| view.keep(cx))),
                            )
                            .child(action(&self.keys, "Dismiss", cx).on_click(cx.listener(
                                |view, _, _, cx| {
                                    view.result = None;
                                    view.message = "Comparison dismissed.".into();
                                    cx.notify();
                                },
                            ))),
                    );
                }
            } else {
                body = body.child(self.answer_form(window, cx));
            }
        }
        if !self.message.is_empty() {
            body = body.child(status("compare-message", self.message.clone()));
        }
        if !self.kept.is_empty() {
            body = body.child(heading("kept-heading", 2, "Kept notes for these studies").text_xl());
        }
        for note in &self.kept {
            body = body.child(
                note_view(note)
                    .pt(crate::theme::SECTION_SPACE_SMALL)
                    .border_t_1()
                    .border_color(rgb(crate::theme::BORDER_REVIEW)),
            );
        }
        self.keys
            .embedded_frame("revision-scroll", &self.focus, Some("LightTable"))
            .on_action(
                cx.listener(|view, _: &crate::keymap::CycleComparison, _, cx| {
                    if view.has_photos() {
                        view.mode = view.mode.next();
                        cx.notify();
                    }
                }),
            )
            .on_action(
                cx.listener(|view, action: &crate::keymap::MoveCursor, _, cx| {
                    if view.has_photos() && action.0 != 0 {
                        view.adjust(action.0);
                        cx.notify();
                    }
                }),
            )
            .size_full()
            .bg(rgb(crate::theme::SURFACE))
            .text_color(rgb(crate::theme::TEXT_REVIEW))
            .child(
                body.child(action(&self.keys, "Return to sketchbook", cx).on_click(
                    |_, window, cx| window.dispatch_action(Box::new(crate::keymap::Dismiss), cx),
                )),
            )
    }
}
