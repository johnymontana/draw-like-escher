use super::*;

#[derive(Clone, Copy)]
pub(super) enum Page {
    Index,
    Term(usize),
}

impl Techniques {
    pub(crate) fn show_term(&mut self, index: usize) {
        self.glossary = Some(Page::Term(index));
    }

    pub(super) fn change_page(
        &mut self,
        next: Option<Page>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.glossary = next;
        self.scroll.set_offset(Default::default());
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(super) fn glossary_page(
        &mut self,
        mut body: Stateful<Div>,
        page: Page,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (label, target) = match page {
            Page::Index => ("Return to techniques", None),
            Page::Term(_) => ("All glossary terms", Some(Page::Index)),
        };
        body = body.child(
            self.keys
                .control("glossary-back", label, cx)
                .map(button)
                .self_start()
                .child(label)
                .on_click(
                    cx.listener(move |this, _, window, cx| this.change_page(target, window, cx)),
                ),
        );
        match page {
            Page::Index => {
                let mut terms = div().flex().flex_wrap().gap(theme::GAP_ROW);
                for (index, (term, _)) in self.pack.glossary().enumerate() {
                    terms = terms.child(
                        self.keys
                            .control(
                                SharedString::from(format!("glossary-{index}")),
                                term.term.clone(),
                                cx,
                            )
                            .map(button)
                            .child(term.term.clone())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.change_page(Some(Page::Term(index)), window, cx)
                            })),
                    );
                }
                body.child(terms)
            }
            Page::Term(index) => {
                let (term, asset) = self
                    .pack
                    .glossary()
                    .nth(index)
                    .expect("selection comes from this pack");
                let width = (crate::player::framed_room_width(window) - 60.).clamp(64., 640.);
                let height = (f32::from(window.viewport_size().height) * 0.43).max(64.);
                body.child(heading("glossary-term", 2, term.term.clone()).text_xl())
                    .child(words("glossary-definition", term.definition.clone()))
                    .child(
                        picture("glossary-image", asset.description.clone())
                            .relative()
                            .w(px(width))
                            .h(px(height))
                            .child(
                                img(asset.file.clone())
                                    .absolute()
                                    .inset_0()
                                    .w(px(width))
                                    .h(px(height))
                                    .object_fit(ObjectFit::Contain),
                            ),
                    )
                    .child(words("glossary-observation", term.observation.clone()))
                    .child(
                        div()
                            .text_sm()
                            .child(words("glossary-credit", asset.attribution.clone())),
                    )
            }
        }
    }
}
