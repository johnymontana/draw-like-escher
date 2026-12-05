//! Rehearse a paper interface with the learner's own ordered study cards.
use crate::player::accessibility::{WindowKeys, heading, status};
use crate::printing::{document, escape_html, image_data, open_export};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::input::InputState;
use std::{collections::HashMap, path::PathBuf, rc::Rc};
use studio_library::{Attempt, Library, Uuid};

const ROLES: [&str; 4] = ["Start", "Entry", "Confirmation", "Missing field"];
const PAPER_TEST: &str = "Give the reader a task and show one drawing. Record their first action before revealing the next card. Try a completed entry, then an entry with a missing field. Keep the facilitator key out of view during a reader or solo shuffle test.";
const EMPTY_BRANCH: &str = "A required field is empty. Draw a short message beside that field and show where the reader can return to finish.";

/// How a drawing is named, as in the sketchbook: never by its stored caption alone.
#[derive(Clone)]
pub(crate) struct Names {
    /// "The shape inside a handle, 2nd attempt · p. 4 · Tuesday", for the screen.
    pub title: String,
    /// The same title with its calendar date, for paper that outlives "today".
    pub printed: String,
    /// The caption the learner wrote, or none for an older automatic caption.
    pub caption: Option<String>,
}

/// Names one drawing among every saved drawing, which numbers its attempts.
pub(crate) type Namer = Rc<dyn Fn(&Attempt, &[Attempt]) -> Names>;

#[derive(Clone)]
struct Card {
    names: Names,
    image: Option<PathBuf>,
}

fn cut_cards(cards: &[Card]) -> anyhow::Result<String> {
    let mut body = String::from(
        "<h1>Paper screen rehearsal</h1><p>Copy each paper drawing into its blank space before cutting. Cut out the drawings and give the reader one at a time.</p><table>",
    );
    for index in 0..ROLES.len() {
        if index % 2 == 0 {
            body.push_str("<tr>");
        }
        body.push_str("<td>");
        if let Some(file) = cards.get(index).and_then(|card| card.image.as_ref()) {
            body.push_str(&format!(r#"<img style="width:100%;height:43mm;object-fit:contain" alt="Paper screen drawing" src="{}">"#, image_data(file)?));
        } else {
            body.push_str(r#"<div class="blank"></div>"#);
        }
        body.push_str("</td>");
        if index % 2 == 1 {
            body.push_str("</tr>");
        }
    }
    body.push_str(&format!("</table><section class='page'><h2>Facilitator key</h2><p>{PAPER_TEST}</p><p>Before cutting, match the four positions on the sheet to this list, reading across each row.</p><ol>"));
    for (index, role) in ROLES.iter().enumerate() {
        body.push_str(&format!("<li><b>{role}</b>"));
        if let Some(card) = cards.get(index) {
            body.push_str(&format!("<p>{}</p>", escape_html(&card.names.printed)));
            if let Some(caption) = &card.names.caption {
                body.push_str(&format!("<p>{}</p>", escape_html(caption)));
            }
        } else if index == Frame::Missing.index() {
            body.push_str(&format!("<p>{EMPTY_BRANCH}</p>"));
        }
        body.push_str("</li>");
    }
    body.push_str(
        "</ol><p>Reader’s action or hesitation _____________________________</p></section>",
    );
    Ok(document("Paper screen rehearsal", &body))
}
struct Deck {
    cards: HashMap<Uuid, Card>,
    edition: Vec<Uuid>,
    flows: Vec<Vec<Uuid>>,
}

impl Deck {
    async fn load(library: &Library, namer: &Namer) -> anyhow::Result<Self> {
        let edition = library.edition().await?;
        let flows = library.paper_flows().await?;
        let saved = library.portfolio().await?;
        let mut cards = HashMap::new();
        for id in edition
            .iter()
            .take(4)
            .chain(flows.iter().flatten())
            .copied()
        {
            if cards.contains_key(&id) {
                continue;
            }
            if let Some(study) = library.attempt(id).await? {
                let image = match study.media.clone() {
                    Some(media) => Some(library.drawing_display_path(study.id, media).await?),
                    None => None,
                };
                let names = namer(&study, &saved);
                cards.insert(id, Card { names, image });
            }
        }
        Ok(Self {
            edition,
            flows,
            cards,
        })
    }
    fn title(&self, id: Uuid) -> String {
        self.cards
            .get(&id)
            .map(|c| c.names.title.clone())
            .unwrap_or_else(|| "Untitled study".into())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Frame {
    Start,
    Entry,
    Confirmation,
    Missing,
}
impl Frame {
    fn index(self) -> usize {
        match self {
            Self::Start => 0,
            Self::Entry => 1,
            Self::Confirmation => 2,
            Self::Missing => 3,
        }
    }
}

pub(crate) struct ArrangeEdition;
impl EventEmitter<ArrangeEdition> for Screens {}

pub(crate) fn edition_instruction(count: usize) -> &'static str {
    match count {
        0 => {
            "Choose three drawings in Portfolio, in this order: the starting screen, data entry, then confirmation."
        }
        1 => "Your first drawing is the start. Add an entry drawing and a confirmation drawing.",
        2 => "Add one confirmation drawing after your start and entry.",
        _ => {
            "The first three drawings are the start, entry and confirmation. An optional fourth shows a missing field."
        }
    }
}

pub(crate) struct Screens {
    library: Library,
    namer: Namer,
    deck: Option<Deck>,
    selected: Vec<Uuid>,
    frame: Frame,
    reader_view: bool,
    task: Entity<InputState>,
    notes: Vec<String>,
    editor: Entity<InputState>,
    busy: bool,
    note_busy: bool,
    message: String,
    focus: FocusHandle,
    keys: WindowKeys,
}

impl Focusable for Screens {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

pub(crate) fn stage(
    library: Library,
    namer: Namer,
    keys: WindowKeys,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Screens> {
    let tool = cx.new(|cx| {
        let editor = cx
            .new(|cx| InputState::new(window, cx).placeholder("Which action did the reader try?"));
        Screens {
            library,
            namer,
            deck: None,
            selected: vec![],
            frame: Frame::Start,
            reader_view: false,
            task: cx.new(|cx| {
                InputState::new(window, cx).placeholder("What should the reader try to do?")
            }),
            notes: vec![],
            editor,
            busy: false,
            note_busy: false,
            message: String::new(),
            focus: cx.focus_handle(),
            keys,
        }
    });
    tool.update(cx, |this, cx| this.refresh(cx));
    tool
}

fn button(
    keys: &WindowKeys,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    cx: &mut App,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    keys.control(id.into(), label.clone(), cx)
        .border_1()
        .border_color(rgb(crate::theme::BORDER_SCREENS_CONTROL))
        .rounded(crate::theme::RADIUS_SCREENS_CONTROL)
        .px(crate::theme::CHIP_PAD_X)
        .py(crate::theme::CHIP_PAD_Y)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(crate::theme::HOVER_SCREENS_CONTROL)))
        .child(label)
}

impl Screens {
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        // A returned edition may have a different order. Offer flow actions only with the fresh deck.
        self.deck = None;
        self.message = "Looking up your edition…".into();
        cx.notify();
        let lib = self.library.clone();
        let namer = self.namer.clone();
        cx.spawn(async move |this, cx| {
            let result = Deck::load(&lib, &namer).await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(deck) => {
                        let keep_selection = deck.flows.contains(&this.selected);
                        let first = deck.flows.first().cloned();
                        this.deck = Some(deck);
                        this.message.clear();
                        if !keep_selection {
                            if let Some(ids) = first {
                                this.select(ids, cx);
                            } else {
                                this.selected.clear();
                                this.notes.clear();
                            }
                        }
                    }
                    Err(err) => {
                        this.message = format!(
                            "Could not open the paper screens. {}",
                            crate::trouble::plain(&err)
                        )
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn select(&mut self, ids: Vec<Uuid>, cx: &mut Context<Self>) {
        let Some(&id) = ids.first() else { return };
        self.selected = ids;
        self.frame = Frame::Start;
        self.notes.clear();
        let library = self.library.clone();
        cx.spawn(async move |this, cx| {
            let result = library.reader_notes(id).await;
            let _ = this.update(cx, |this, cx| {
                if this.selected.first() == Some(&id) {
                    match result {
                        Ok(notes) => this.notes = notes,
                        Err(err) => {
                            this.message = format!(
                                "Could not read the test notes. {}",
                                crate::trouble::plain(&err)
                            )
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn use_edition(&mut self, cx: &mut Context<Self>) {
        let Some(deck) = self.deck.as_ref() else {
            return;
        };
        let ids: Vec<_> = deck.edition.iter().take(4).copied().collect();
        if self.busy || ids.len() < 3 {
            return;
        }
        let library = self.library.clone();
        self.busy = true;
        cx.spawn(async move |this, cx| {
            let result = library.save_paper_flow(ids.clone()).await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(()) => {
                        if let Some(deck) = this.deck.as_mut() {
                            if let Some(existing) =
                                deck.flows.iter_mut().find(|f| f.first() == ids.first())
                            {
                                *existing = ids.clone()
                            } else {
                                deck.flows.push(ids.clone())
                            }
                        }
                        this.select(ids, cx);
                        this.message = "Saved this screen order.".into();
                    }
                    Err(err) => {
                        this.message =
                            format!("Could not save this flow. {}", crate::trouble::plain(&err))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected.first().copied() else {
            return;
        };
        let note = self.editor.read(cx).value().trim().to_owned();
        if self.note_busy || note.is_empty() {
            return;
        }
        let lib = self.library.clone();
        self.note_busy = true;
        let window = window.window_handle();
        cx.spawn(async move |this, cx| {
            let result = lib.add_reader_note(id, note.clone()).await;
            let _ = window.update(cx, |_, win, cx| {
                this.update(cx, |this, cx| {
                    this.note_busy = false;
                    match result {
                        Ok(()) if this.selected.first() == Some(&id) => {
                            if !this.notes.contains(&note) {
                                this.notes.push(note.clone());
                            }
                            if this.editor.read(cx).value().trim() == note {
                                this.editor
                                    .update(cx, |input, cx| input.set_value("", win, cx));
                            }
                            this.message = "Reader note saved with the start study.".into();
                        }
                        Ok(()) => (),
                        Err(err) => {
                            this.message = format!(
                                "Could not save the reader note. {}",
                                crate::trouble::plain(&err)
                            )
                        }
                    }
                    cx.notify();
                })
            });
        })
        .detach();
    }
    fn turn(&self, label: &'static str, target: Frame, cx: &mut Context<Self>) -> Stateful<Div> {
        button(&self.keys, label, label, cx).on_click(cx.listener(move |this, _, _, cx| {
            this.frame = target;
            this.reader_view = true;
            cx.notify();
        }))
    }
    fn view_switch(&self, show: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = if show {
            "Show card to reader"
        } else {
            "Facilitator controls"
        };
        button(&self.keys, "reader-view-switch", label, cx).on_click(cx.listener(
            move |this, _, window, cx| {
                this.reader_view = show;
                this.focus.focus(window, cx);
                cx.notify();
            },
        ))
    }

    fn render_test(&self, deck: &Deck, cx: &mut Context<Self>) -> Div {
        let index = self.frame.index();
        let mut content = div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .mt(crate::theme::SECTION_SPACE_SMALL)
            .p(crate::theme::CARD_PAD)
            .bg(rgb(crate::theme::SURFACE_CARD))
            .border_1()
            .border_color(rgb(crate::theme::BORDER_CARD))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(crate::theme::ACCENT_CARD_LABEL))
                    .child(format!("Card {}  ·  {}", index + 1, ROLES[index])),
            );
        if let Some(id) = self.selected.get(index) {
            if let Some(card) = deck.cards.get(id) {
                content = content.child(div().text_xl().child(deck.title(*id)));
                if let Some(caption) = &card.names.caption {
                    content = content.child(caption.clone());
                }
                if let Some(path) = &card.image {
                    content = content.child(
                        img(path.clone())
                            .w_full()
                            .h(px(165.))
                            .object_fit(ObjectFit::Contain),
                    );
                }
            }
        } else {
            content = content.child(EMPTY_BRANCH);
        }
        let mut actions = div().flex().flex_wrap().gap(crate::theme::GAP_ROW);
        actions = match self.frame {
            Frame::Start => actions.child(self.turn("Begin entry", Frame::Entry, cx)),
            Frame::Entry => actions
                .child(self.turn("Submit completed field", Frame::Confirmation, cx))
                .child(self.turn("Submit empty field", Frame::Missing, cx)),
            Frame::Confirmation => actions.child(self.turn("Restart test", Frame::Start, cx)),
            Frame::Missing => actions.child(self.turn("Correct the field", Frame::Entry, cx)),
        };
        content.child(actions)
    }
}
fn reader_prompt(task: &str) -> &str {
    let task = task.trim();
    if task.is_empty() {
        "Point to what you would do next."
    } else {
        task
    }
}

/// The reading view for a participant only receives the displayed image and their task.
fn participant_reading(
    task: &str,
    image: Option<&std::path::Path>,
) -> crate::tool_reading::ToolReading {
    let mut page = crate::tool_reading::ToolReading::new("Reader view");
    page.paragraph(reader_prompt(task));
    if let Some(path) = image {
        page.image(path, "Paper screen drawing");
    } else {
        page.paragraph("Use the paper drawing your facilitator shows you.");
    }
    page
}

impl crate::tool_reading::ReadableTool for Screens {
    fn reading(&self, cx: &App) -> crate::tool_reading::ToolReading {
        let mut page = crate::tool_reading::ToolReading::new("Paper screens");
        let Some(deck) = &self.deck else {
            page.paragraph(&self.message);
            return page;
        };
        let index = self.frame.index();
        let card = self.selected.get(index).and_then(|id| deck.cards.get(id));
        let task = self.task.read(cx).value();
        if self.reader_view {
            return participant_reading(&task, card.and_then(|card| card.image.as_deref()));
        }
        page.paragraph(edition_instruction(deck.edition.len()));
        for (role, id) in ROLES.iter().zip(&deck.edition) {
            page.paragraph(format!("{role} · {}", deck.title(*id)));
        }
        page.paragraph(if deck.edition.len() < 3 {
            "Choose drawings in Portfolio."
        } else {
            "Arrange drawings in Portfolio."
        });
        if !deck.flows.is_empty() {
            page.heading("Saved flows");
            for flow in &deck.flows {
                if let Some(id) = flow.first() {
                    page.paragraph(deck.title(*id));
                }
            }
        }
        if !self.selected.is_empty() {
            page.heading(&format!("Card {} · {}", index + 1, ROLES[index]));
            if let Some(card) = card {
                page.paragraph(&card.names.title);
                if let Some(caption) = &card.names.caption {
                    page.paragraph(caption);
                }
                if let Some(path) = &card.image {
                    page.image(path, "Paper screen drawing");
                }
            } else {
                page.paragraph(EMPTY_BRANCH);
            }
            page.paragraph(format!("Reader’s task: {}", task.trim()));
            page.paragraph(PAPER_TEST);
            page.heading("Reader notes for the start study");
            for note in &self.notes {
                page.paragraph(note);
            }
            let draft = self.editor.read(cx).value();
            if !draft.trim().is_empty() {
                page.paragraph(format!("Unsaved note: {draft}"));
            }
        }
        page.paragraph(&self.message);
        page
    }
}

impl Render for Screens {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut body = self
            .keys
            .embedded_frame("screens-scroll", &self.focus, None)
            .size_full()
            .bg(rgb(crate::theme::SURFACE))
            .text_color(rgb(crate::theme::TEXT_TOOL))
            .p(crate::theme::WINDOW_PAD)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW);
        let Some(deck) = &self.deck else {
            return body.child(status("paper-message", self.message.clone()));
        };
        if self.reader_view {
            let task = self.task.read(cx).value();
            let prompt = reader_prompt(&task);
            let image = self
                .selected
                .get(self.frame.index())
                .and_then(|id| deck.cards.get(id))
                .and_then(|card| card.image.as_ref());
            return body
                .child(heading("reader-task", 1, prompt.to_owned()).text_xl())
                .when_else(
                    image.is_some(),
                    |el| {
                        el.children(image.map(|path| {
                            crate::player::accessibility::picture(
                                "reader-drawing",
                                "Paper screen drawing",
                            )
                            .relative()
                            .w_full()
                            .h(window.viewport_size().height * 0.58)
                            .child(
                                img(path.clone())
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full()
                                    .object_fit(ObjectFit::Contain),
                            )
                        }))
                    },
                    |el| el.child("Use the paper drawing your facilitator shows you."),
                )
                .child(self.view_switch(false, cx));
        }
        body = body.child(
            heading("paper-title", 1, "Paper screens")
                .text_2xl()
                .font_family(crate::theme::DISPLAY_FAMILY),
        );
        let ids = deck.edition.iter().take(4).copied().collect::<Vec<_>>();
        body = body.child(edition_instruction(ids.len())).child(
            button(
                &self.keys,
                "prepare-edition",
                if ids.len() < 3 {
                    "Choose drawings in Portfolio"
                } else {
                    "Arrange drawings in Portfolio"
                },
                cx,
            )
            .on_click(cx.listener(|_, _, _, cx| cx.emit(ArrangeEdition))),
        );
        if ids.len() >= 3 {
            let list = ids
                .iter()
                .enumerate()
                .map(|(i, id)| format!("{} · {}", ROLES[i], deck.title(*id)))
                .collect::<Vec<_>>()
                .join("     ");
            let same = deck.flows.contains(&ids);
            let replaces = deck.flows.iter().any(|f| f.first() == ids.first());
            body = body.child(div().text_sm().child(list));
            if !same {
                body = body.child(
                    button(
                        &self.keys,
                        "use-edition",
                        if replaces {
                            "Replace flow with this edition order"
                        } else {
                            "Save edition as a flow"
                        },
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.use_edition(cx))),
                );
            }
        }
        if !deck.flows.is_empty() {
            let mut list = div()
                .flex()
                .flex_wrap()
                .gap(crate::theme::GAP_ROW)
                .child("Saved flows");
            for (index, ids) in deck.flows.iter().enumerate() {
                if let Some(first) = ids.first() {
                    let chosen = ids.clone();
                    list = list.child(
                        button(&self.keys, format!("flow-{index}"), deck.title(*first), cx)
                            .on_click(cx.listener(move |this, _, win, cx| {
                                if this.selected != chosen {
                                    this.editor
                                        .update(cx, |input, cx| input.set_value("", win, cx));
                                    this.message.clear();
                                }
                                this.select(chosen.clone(), cx);
                                cx.notify();
                            })),
                    );
                }
            }
            body = body.child(list);
        }
        if !self.selected.is_empty() {
            let cards: Vec<_> = self
                .selected
                .iter()
                .filter_map(|id| deck.cards.get(id).cloned())
                .collect();
            body = body
                .child("Reader’s task")
                .child(self.keys.field(&self.task, "Reader’s task", cx))
                .child(self.view_switch(true, cx))
                .child(self.render_test(deck, cx))
                .child(
                    button(&self.keys, "print-cards", "Export cut cards", cx).on_click(
                        move |_, window, cx| {
                            let cards = cards.clone();
                            open_export(
                                "Export screen cards",
                                "paper-screens.html",
                                move || cut_cards(&cards),
                                window,
                                cx,
                            );
                        },
                    ),
                )
                .child(div().text_sm().child(PAPER_TEST))
                .child("Reader notes for the start study");
            for note in &self.notes {
                body = body.child(
                    div()
                        .border_l_2()
                        .border_color(rgb(crate::theme::QUOTE_BAR_NOTES))
                        .pl(crate::theme::INDENT_NARROW)
                        .child(note.clone()),
                );
            }
            body = body
                .child(
                    self.keys
                        .field(&self.editor, "Which action did the reader try?", cx),
                )
                .child(
                    button(&self.keys, "save-note", "Save reader note", cx)
                        .on_click(cx.listener(|this, _, win, cx| this.note(win, cx))),
                );
        }
        if !self.message.is_empty() {
            body = body.child(status("paper-message", self.message.clone()));
        }
        body
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn participant_transcript_only_shows_the_task_and_current_drawing() {
        let page = super::participant_reading("  Choose a <field>  ", None);
        assert_eq!(page.title, "Reader view");
        assert_eq!(
            page.body,
            "<h1>Reader view</h1><p>Choose a &lt;field&gt;</p><p>Use the paper drawing your facilitator shows you.</p>"
        );
        let with_photo =
            super::participant_reading("", Some(std::path::Path::new("/tmp/paper-sheet.png")));
        assert!(with_photo.body.contains("Point to what you would do next."));
        assert!(with_photo.body.contains("alt=\"Paper screen drawing\""));
        assert!(!with_photo.body.contains(super::PAPER_TEST));
    }

    use super::{Card, Names, cut_cards};

    fn card(caption: Option<&str>) -> Card {
        Card {
            names: Names {
                title: "Sign-in screen, 2nd attempt · p. 12 · today".into(),
                printed: "Sign-in screen, 2nd attempt · p. 12 · 3 December 2026".into(),
                caption: caption.map(str::to_owned),
            },
            image: None,
        }
    }

    /// Cut cards name each drawing by its title, with the notebook page and date, and add the
    /// learner's own caption; they never print "Notebook ·" or an automatic caption
    /// (I-craft-wording).
    #[test]
    fn cut_cards_name_drawings_by_title_and_page() {
        let html = cut_cards(&[card(None), card(Some("Where the reader <hesitated>"))]).unwrap();
        assert_eq!(
            html.matches("<p>Sign-in screen, 2nd attempt · p. 12 · 3 December 2026</p>")
                .count(),
            2
        );
        assert!(html.contains("<p>Where the reader &lt;hesitated&gt;</p>"));
        let fronts = html.split("<section class='page'>").next().unwrap();
        for cue in [
            "Confirmation",
            "Missing field",
            "Sign-in screen",
            "Where the reader",
        ] {
            assert!(!fronts.contains(cue), "{cue}");
        }
        assert!(!html.contains("Notebook ·") && !html.contains("today"));
    }
}
