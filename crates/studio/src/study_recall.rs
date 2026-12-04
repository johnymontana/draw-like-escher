//! Local opt-in trial. A recognized question retrieves the learner's stored sheets.
use super::*;

const GAP_SKILLS: [&str; 3] = ["negative-space", "figure-ground", "translation-tiling"];

#[derive(Default)]
enum Results {
    #[default]
    Ready,
    Finding,
    Unknown,
    Found(Vec<Attempt>),
    Failed(String),
}

pub(super) struct Recall {
    input: Entity<InputState>,
    _input_events: Subscription,
    revision: u64,
    results: Results,
}

fn asks_about_gaps(question: &str) -> bool {
    let words: Vec<_> = question
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let has_opening = words
        .iter()
        .any(|w| matches!(w.as_str(), "opening" | "openings"));
    let drawing_context = words.iter().any(|w| {
        matches!(
            w.as_str(),
            "drawing"
                | "drawings"
                | "draw"
                | "drew"
                | "drawn"
                | "sketch"
                | "page"
                | "pages"
                | "mug"
                | "cup"
                | "handle"
                | "tile"
                | "tiles"
                | "shape"
                | "shapes"
        )
    });
    words.iter().any(|w| matches!(w.as_str(), "gap" | "gaps"))
        || (has_opening && (words.len() == 1 || drawing_context))
        || words.windows(2).any(|w| {
            matches!(
                (w[0].as_str(), w[1].as_str()),
                ("negative", "space" | "spaces")
                    | ("space" | "spaces", "between")
                    | ("figure", "ground")
            )
        })
}

impl Player {
    pub(super) fn open_recall(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.desk.scroll.set_offset(Default::default());
        let input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Where have I drawn gaps between shapes?")
        });
        input.focus_handle(cx).focus(window, cx);
        let input_events = cx.subscribe(&input, |this, _, event, cx| match event {
            InputEvent::PressEnter { .. } => this.find_recalled_sheets(cx),
            InputEvent::Change => {
                if let Some(recall) = &mut this.desk.flat.recall {
                    recall.revision = recall.revision.wrapping_add(1);
                    recall.results = Results::Ready;
                    cx.notify();
                }
            }
            _ => {}
        });
        self.desk.flat.recall = Some(Recall {
            input,
            _input_events: input_events,
            revision: 0,
            results: Results::Ready,
        });
        cx.notify();
    }

    fn find_recalled_sheets(&mut self, cx: &mut Context<Self>) {
        let Some(recall) = &mut self.desk.flat.recall else {
            return;
        };
        recall.revision = recall.revision.wrapping_add(1);
        let revision = recall.revision;
        let input = recall.input.clone();
        if !asks_about_gaps(input.read(cx).value().as_ref()) {
            recall.results = Results::Unknown;
            cx.notify();
            return;
        }
        let Some(library) = self.desk.library.clone() else {
            recall.results =
                Results::Failed("The sketchbook is opening. Try again shortly.".into());
            cx.notify();
            return;
        };
        recall.results = Results::Finding;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result: anyhow::Result<Vec<Attempt>> = async {
                let mut studies = vec![];
                for skill in GAP_SKILLS {
                    studies.extend(library.recent_for_skill(skill.to_owned(), 3).await?);
                }
                studies.sort_by_key(|page| (std::cmp::Reverse(page.captured_at_ms), page.id));
                Ok(studies)
            }
            .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(recall) = &mut this.desk.flat.recall
                    && recall.input == input
                    && recall.revision == revision
                {
                    recall.results = match result {
                        Ok(studies) => Results::Found(studies),
                        Err(error) => Results::Failed(crate::trouble::plain(&error)),
                    };
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn recall_screen(
        &self,
        recall: &Recall,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        self.presentation.keys.region(Some(&self.desk.scroll));
        let content = self.recall_view(recall, cx);
        if compact {
            // The compact player already scrolls the entire page with this handle.
            return div().min_h_full().child(content);
        }
        div().size_full().min_h_0().flex().flex_col().child(
            div()
                .id("study-recall-scroll")
                .track_scroll(&self.desk.scroll)
                .overflow_y_scroll()
                .flex_1()
                .min_h_0()
                .child(content),
        )
    }

    fn recall_view(&self, recall: &Recall, cx: &mut Context<Self>) -> Div {
        let mut body = div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .p(crate::theme::SHEET_PAD)
            .child(heading("recall-heading", 1, "Find earlier studies").text_2xl())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(crate::theme::GAP_ROW)
                    .child(
                        self.link("recall-close", "Return to drawers")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.back_to_drawers(cx);
                            })),
                    )
                    .child(self.display_toggle(cx)),
            )
            .child(words(
                "recall-field-label",
                "Ask about gaps or negative space in your drawings.",
            ))
            .child(Input::new(&recall.input).aria_label("Question about your drawings"))
            .child(
                self.link("find-studies", "Find studies")
                    .self_start()
                    .on_click(cx.listener(|this, _, _, cx| this.find_recalled_sheets(cx))),
            );
        let message = match &recall.results {
            Results::Ready => return body,
            Results::Unknown => {
                "This trial recognizes questions about gaps, openings and negative space."
                    .to_owned()
            }
            Results::Finding => "Looking in your sketchbook…".to_owned(),
            Results::Failed(reason) => format!("Could not look up the drawings. {reason}"),
            Results::Found(studies) if studies.is_empty() => {
                "Your sketchbook has no saved drawings for these skills yet.".to_owned()
            }
            Results::Found(studies) => {
                body = body.child(status(
                    "recall-count",
                    format!(
                        "{} matching {}. Up to three recent sheets per skill.",
                        studies.len(),
                        if studies.len() == 1 {
                            "sheet"
                        } else {
                            "sheets"
                        }
                    ),
                ));
                for drawing in studies {
                    let id = drawing.id;
                    let title = self.attempt_title(drawing);
                    let caption = self.own_caption(drawing);
                    let row = div()
                        .flex()
                        .flex_col()
                        .gap(crate::theme::GAP_TIGHT)
                        .child(
                            self.link(SharedString::from(format!("recall-{id}")), title)
                                .self_start()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.desk.flat.recall = None;
                                    this.show_flat_sheet(id, cx);
                                })),
                        )
                        .child(words(
                            SharedString::from(format!("recall-skill-{id}")),
                            self.skill_title(&drawing.skill_id),
                        ))
                        .when_some(caption, |row, caption| {
                            row.child(words(
                                SharedString::from(format!("recall-caption-{id}")),
                                caption,
                            ))
                        });
                    body = body.child(row);
                }
                return body;
            }
        };
        body.child(status("recall-status", message))
    }
}

#[cfg(test)]
mod tests {
    use super::asks_about_gaps;
    #[test]
    fn routing_uses_whole_terms_and_names_its_scope() {
        for q in [
            "Where are my GAPS?",
            "Which page has negative space?",
            "Space between two leaves",
            "Which page shows the opening in the mug handle?",
        ] {
            assert!(asks_about_gaps(q));
        }
        for q in [
            "",
            "gapless tiles",
            "tone of the sky",
            "A negative outcome",
            "What are the opening hours?",
        ] {
            assert!(!asks_about_gaps(q));
        }
    }
}
