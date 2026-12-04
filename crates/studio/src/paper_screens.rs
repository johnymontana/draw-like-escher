//! Rehearse a paper interface with the learner's own ordered study cards.
use crate::player::accessibility::{WindowKeys, heading, status};
use crate::printing::{document, escape_html, image_data, open_export};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::{Root, input::InputState};
use std::{collections::HashMap, path::PathBuf, rc::Rc};
use studio_library::{Attempt, Library, Uuid};

const ROLES: [&str; 4] = ["Start", "Entry", "Confirmation", "Missing field"];
const PAPER_TEST: &str = "Lay out the three numbered cards face down. Ask a reader to start at card 1 and point to each action. At card 2 first accept a completed field and reveal card 3. Restart, leave the field empty, and reveal the error card. Return to card 2, correct the field and finish. Record the actual tap or hesitation.";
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
    let mut body = format!(
        "<h1>Paper screen rehearsal</h1><p>{PAPER_TEST}</p><p>Cut along the borders. Copy the screen from your notebook into any blank panel.</p><table>"
    );
    for (index, role) in ROLES.iter().enumerate() {
        if index % 2 == 0 {
            body.push_str("<tr>");
        }
        body.push_str(&format!("<td><b>{} · {role}</b>", index + 1));
        if let Some(card) = cards.get(index) {
            // The title carries the notebook page and the date the drawing was made.
            let title = escape_html(&card.names.printed);
            body.push_str(&format!("<p>{title}</p>"));
            if let Some(caption) = &card.names.caption {
                body.push_str(&format!("<p>{}</p>", escape_html(caption)));
            }
            if let Some(file) = &card.image {
                body.push_str(&format!(r#"<img style="width:100%;height:43mm;object-fit:contain" alt="{title}" src="{}">"#, image_data(file)?));
            } else {
                body.push_str(r#"<div class="blank"></div>"#);
            }
        } else {
            body.push_str(&format!(
                r#"<p>{EMPTY_BRANCH}</p><div class="blank"></div>"#
            ));
        }
        body.push_str("</td>");
        if index % 2 == 1 {
            body.push_str("</tr>");
        }
    }
    body.push_str("</table><p>Reader’s action or hesitation _____________________________</p>");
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
                    Some(media) => Some(library.media_path(media).await?),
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

struct Screens {
    library: Library,
    namer: Namer,
    deck: Option<Deck>,
    selected: Vec<Uuid>,
    frame: Frame,
    notes: Vec<String>,
    editor: Entity<InputState>,
    busy: bool,
    note_busy: bool,
    message: String,
    focus: FocusHandle,
    keys: WindowKeys,
}

pub fn open(library: Library, namer: Namer, cx: &mut App) -> anyhow::Result<()> {
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("Paper screens".into()),
            ..Default::default()
        }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(740.), px(720.)),
            cx,
        ))),
        ..Default::default()
    };
    crate::open_window(cx, options, move |window, cx| {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let tool = cx.new(|cx| {
            let editor = cx.new(|cx| {
                InputState::new(window, cx).placeholder("Which action did the reader try?")
            });
            Screens {
                library,
                namer,
                deck: None,
                selected: vec![],
                frame: Frame::Start,
                notes: vec![],
                editor,
                busy: false,
                note_busy: false,
                message: "Looking up your edition…".into(),
                focus,
                keys: WindowKeys::default(),
            }
        });
        tool.update(cx, |this, cx| this.load(cx));
        cx.new(|cx| Root::new(tool, window, cx))
    })?;
    Ok(())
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
    fn load(&mut self, cx: &mut Context<Self>) {
        let lib = self.library.clone();
        let namer = self.namer.clone();
        cx.spawn(async move |this, cx| {
            let result = Deck::load(&lib, &namer).await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(deck) => {
                        let first = deck.flows.first().cloned();
                        this.deck = Some(deck);
                        this.message.clear();
                        if let Some(ids) = first {
                            this.select(ids, cx);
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
            cx.notify();
        }))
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
impl Render for Screens {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut body = self
            .keys
            .frame("screens-scroll", &self.focus, None)
            .size_full()
            .bg(rgb(crate::theme::SURFACE))
            .text_color(rgb(crate::theme::TEXT_TOOL))
            .p(crate::theme::WINDOW_PAD)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        heading("paper-title", 1, "Paper screens")
                            .text_2xl()
                            .font_family(crate::theme::DISPLAY_FAMILY),
                    )
                    .child(
                        button(&self.keys, "back", "Back to portfolio", cx)
                            .on_click(|_, win, _| win.remove_window()),
                    ),
            );
        let Some(deck) = &self.deck else {
            return body.child(status("paper-message", self.message.clone()));
        };
        let ids = deck.edition.iter().take(4).copied().collect::<Vec<_>>();
        if ids.len() < 3 {
            body=body.child("In Portfolio, add at least three studies to your edition. Order them as start, data entry and confirmation. An optional fourth drawing shows the missing-field error.");
        } else {
            let list = ids
                .iter()
                .enumerate()
                .map(|(i, id)| format!("{} · {}", ROLES[i], deck.title(*id)))
                .collect::<Vec<_>>()
                .join("     ");
            let same = deck.flows.contains(&ids);
            let replaces = deck.flows.iter().any(|f| f.first() == ids.first());
            body=body.child("The first three edition drawings supply the start, entry and confirmation screens. A fourth supplies your error screen. Reorder drawings in Portfolio before saving.").child(div().text_sm().child(list));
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
                .child(self.render_test(deck, cx))
                .child(
                    button(&self.keys, "print-cards", "Export cut cards", cx).on_click(
                        move |_, _, cx| {
                            let cards = cards.clone();
                            open_export(
                                "Export screen cards",
                                "paper-screens.html",
                                move || cut_cards(&cards),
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
        assert!(!html.contains("Notebook ·") && !html.contains("today"));
    }
}
