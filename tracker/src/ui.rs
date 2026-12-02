use crate::{
    chart,
    form::{Editor, Form},
    model::*,
    store::{Change, IssueAction, Stores},
};
use gpui::{prelude::*, *};
use gpui_component::input::{Input, InputState};
use gpui_component::text::TextView;
use std::time::Duration;

const INK: u32 = 0x202d2b;
const MUTED: u32 = 0x536561;
const BORDER: u32 = 0xd4ddd7;
const ACCENT: u32 = 0x146750;
const PAPER: u32 = 0xf3f5f0;

pub fn caption(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    div().text_xs().text_color(rgb(MUTED)).child(text)
}
pub fn heading(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    div()
        .text_xl()
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}
pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .bg(rgb(0xffffff))
        .border_1()
        .border_color(rgb(BORDER))
        .rounded_lg()
        .p_4()
}
fn row() -> Div {
    div().flex().items_center().gap_2().flex_wrap()
}
fn section(label: &str, value: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(caption(label.to_owned()))
        .child(value.to_owned())
}
fn status(value: &str) -> Div {
    let color = match value {
        "accepted" | "done" | "ready" => ACCENT,
        "in_progress" => 0x315f99,
        "waiting" | "blocked" => 0x956019,
        _ => MUTED,
    };
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(color))
        .child(value.replace('_', " "))
}
fn button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    cx: &Context<Desk>,
    on_click: impl Fn(&mut Desk, &mut Window, &mut Context<Desk>) + 'static,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let label: SharedString = label.into();
    div()
        .id(id)
        .px_3()
        .py_1()
        .text_sm()
        .rounded_md()
        .border_1()
        .border_color(rgb(if active { ACCENT } else { BORDER }))
        .bg(rgb(if active { ACCENT } else { 0xffffff }))
        .text_color(rgb(if active { 0xffffff } else { INK }))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(if active { 0x0b5440 } else { 0xe4ede7 })))
        .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
        .child(label)
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Overview,
    Issues,
    Milestones,
    Decisions,
}
#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Ready,
    Blocked,
    Active,
    Waiting,
    Done,
}

pub struct Desk {
    stores: Stores,
    board: Board,
    page: Page,
    filter: Filter,
    selected: String,
    within: Option<String>,
    search: Entity<InputState>,
    form: Option<Form>,
    busy: bool,
    message: String,
}

impl Desk {
    pub fn new(stores: Stores, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Find an issue by title or ID"));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        let mut desk = Self {
            stores,
            board: Board::default(),
            page: Page::Overview,
            filter: Filter::All,
            selected: String::new(),
            within: None,
            search,
            form: None,
            busy: false,
            message: String::new(),
        };
        desk.sync(None, cx);
        cx.spawn(async move |weak, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(60))
                    .await;
                if weak
                    .update(cx, |this, cx| {
                        if !this.busy && this.form.is_none() {
                            this.sync(None, cx);
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        desk
    }

    fn sync(&mut self, change: Option<Change>, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        let stores = self.stores.clone();
        let writing = change.is_some();
        let task = cx.background_executor().spawn(async move {
            if let Some(edit) = change {
                stores.apply(edit)?;
            }
            Ok::<_, anyhow::Error>(stores.load())
        });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Err(e) => this.message = format!("Update failed. {e:#}"),
                    Ok(board) => {
                        this.board = board;
                        this.message.clear();
                        if writing {
                            this.form = None;
                            this.message = "Saved".into();
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn go(&mut self, page: Page, selection: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.form.is_some() {
            return;
        }
        self.page = page;
        self.selected = selection;
        self.within = None;
        self.filter = Filter::All;
        self.search
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.message.clear();
        cx.notify();
    }

    fn edit_button(
        &self,
        label: &'static str,
        editor: Editor,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        button(label, label, false, cx, move |this, window, cx| {
            if !this.busy {
                this.form = Some(Form::new(editor.clone(), window, cx));
                this.message.clear();
                cx.notify();
            }
        })
    }

    fn link(
        &self,
        page: Page,
        id: &str,
        label: String,
        key: String,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let target = id.to_owned();
        button(key, label, false, cx, move |this, w, cx| {
            this.go(page, target.clone(), w, cx)
        })
    }

    fn overview(&self, cx: &Context<Self>) -> Div {
        let board = &self.board;
        if !board.issues_loaded {
            let message = if self.busy {
                "Loading the shared tracker…"
            } else {
                "Issue statistics unavailable."
            };
            return card().child(message);
        }
        let done = board.issues.iter().filter(|i| i.status == "done").count();
        let active = board
            .issues
            .iter()
            .filter(|i| i.status == "in_progress")
            .count();
        let ready = board.issues.iter().filter(|i| board.ready(i)).count();
        let mut metrics = row();
        for (label, count, filter) in [
            ("Total issues", board.issues.len(), Filter::All),
            ("Ready", ready, Filter::Ready),
            ("In progress", active, Filter::Active),
            ("Completed", done, Filter::Done),
        ] {
            metrics = metrics.child(
                div()
                    .id(label)
                    .flex_1()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(0xffffff))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0xe9efe9)))
                    .child(caption(label))
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(count.to_string()),
                    )
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.go(Page::Issues, String::new(), w, cx);
                        this.filter = filter;
                    })),
            );
        }
        let mut milestones = card().child(heading("Milestones"));
        for m in &board.milestones {
            let members = board
                .issues
                .iter()
                .filter(|i| board.membership.get(&i.id) == Some(&m.id));
            let total = members.clone().count();
            let complete = members.filter(|i| i.status == "done").count();
            milestones = milestones.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .py_1()
                    .child(self.link(
                        Page::Milestones,
                        &m.id,
                        m.title.clone(),
                        format!("overview-{}", m.id),
                        cx,
                    ))
                    .child(caption(format!("{complete} / {total} done"))),
            );
        }
        let mut queue = card().child(heading("Ready to start"));
        for i in board.issues.iter().filter(|i| board.ready(i)).take(6) {
            queue = queue.child(self.link(
                Page::Issues,
                &i.id,
                i.title.clone(),
                format!("ready-{}", i.id),
                cx,
            ));
        }
        if ready == 0 {
            queue = queue.child(caption(
                "No open issues currently meet the prerequisite check.",
            ));
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(metrics)
            .child(chart::burndown(&board.samples))
            .child(milestones)
            .child(queue)
    }

    fn issue_detail(&self, i: &Issue, cx: &Context<Self>) -> Div {
        let b = &self.board;
        let mine = self.stores.owns(i);
        let mut actions = row();
        if i.claim.is_empty() || mine {
            if let Some(m) = b.membership.get(&i.id) {
                actions = actions.child(self.edit_button(
                    "Edit definition",
                    Editor::Definition(i.clone(), m.clone()),
                    cx,
                ));
            }
            actions = actions.child(self.edit_button(
                "Update handoff",
                Editor::Issue(i.clone(), IssueAction::Save),
                cx,
            ));
        }
        let mut state_actions = Vec::new();
        if b.ready(i) {
            state_actions.push(("Claim", IssueAction::Claim));
        }
        if i.status == "draft" {
            state_actions.push(("Publish draft", IssueAction::Publish));
        }
        if mine && i.status == "in_progress" {
            state_actions.extend([
                ("Complete", IssueAction::Complete),
                ("Release", IssueAction::Release),
                ("Park", IssueAction::Park),
            ]);
        }
        if i.status == "waiting" {
            state_actions.push(("Resume", IssueAction::Resume));
        }
        for (label, act) in state_actions {
            actions = actions.child(self.edit_button(label, Editor::Issue(i.clone(), act), cx));
        }
        let mut body = card()
            .child(caption(i.id.clone()))
            .child(heading(i.title.clone()))
            .child(
                row()
                    .child(status(&i.status))
                    .child(caption(format!("Priority {}", i.priority))),
            )
            .child(actions)
            .child(section("Scope", &i.scope))
            .child(section("Acceptance criteria", &i.acceptance));
        for (label, v) in [
            ("Owner", &i.owner),
            ("Work area", &i.surface),
            ("Needs", &i.needs),
            ("Work reference", &i.work_ref),
            ("Handoff", &i.note),
            ("Source", &i.source),
        ] {
            if !v.is_empty() {
                body = body.child(section(label, v));
            }
        }
        if let Some(m) = b.membership.get(&i.id) {
            body = body.child(self.link(
                Page::Milestones,
                m,
                format!("Milestone · {m}"),
                "issue-milestone".into(),
                cx,
            ));
        }
        let mut deps = card().child(heading("Dependencies"));
        for (forward, label) in [(true, "Prerequisites"), (false, "Dependent issues")] {
            let mut links = div().flex().flex_col().gap_1().child(caption(label));
            let mut count = 0;
            for e in b.edges.iter().filter(|e| {
                e.kind == "DEPENDS_ON"
                    && (if forward {
                        e.source == i.id
                    } else {
                        e.target == i.id
                    })
            }) {
                let id = if forward { &e.target } else { &e.source };
                let title = b
                    .issue(id)
                    .map(|p| format!("{}  ·  {}", p.title, p.status))
                    .unwrap_or_else(|| id.clone());
                links =
                    links.child(self.link(Page::Issues, id, title, format!("{label}-{id}"), cx));
                count += 1;
            }
            if count == 0 {
                links = links.child(caption("None"));
            }
            deps = deps.child(links);
        }
        if i.claim.is_empty() && matches!(i.status.as_str(), "open" | "draft" | "waiting") {
            deps = deps.child(
                row()
                    .child(self.edit_button(
                        "Add prerequisite",
                        Editor::Dependency(i.id.clone(), true),
                        cx,
                    ))
                    .child(self.edit_button(
                        "Remove prerequisite",
                        Editor::Dependency(i.id.clone(), false),
                        cx,
                    )),
            );
        }
        let mut detail = div().flex().flex_col().gap_3().child(body).child(deps);
        for d in b.decisions.iter().filter(|d| d.issue_ids.contains(&i.id)) {
            detail = detail.child(self.link(
                Page::Decisions,
                &d.name,
                format!("Decision · {}", d.title),
                format!("adr-{}", d.name),
                cx,
            ));
        }
        detail
    }

    fn issues(&self, cx: &Context<Self>) -> Div {
        let mut filters = row();
        for (f, name) in [
            (Filter::All, "All"),
            (Filter::Ready, "Ready"),
            (Filter::Blocked, "Blocked"),
            (Filter::Active, "In progress"),
            (Filter::Waiting, "Waiting"),
            (Filter::Done, "Done"),
        ] {
            filters = filters.child(button(
                name,
                name,
                self.filter == f,
                cx,
                move |this, _, cx| {
                    this.filter = f;
                    this.selected.clear();
                    cx.notify();
                },
            ));
        }
        let mut panel = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Input::new(&self.search))
            .child(filters);
        if let Some(m) = &self.within {
            panel = panel.child(button(
                "clear-m",
                format!("{m}  ×"),
                true,
                cx,
                |this, _, cx| {
                    this.within = None;
                    cx.notify();
                },
            ));
        }
        let text = self.search.read(cx).value().to_lowercase();
        let matches: Vec<_> = self
            .board
            .issues
            .iter()
            .filter(|i| {
                let matches_status = match self.filter {
                    Filter::All => true,
                    Filter::Ready => self.board.ready(i),
                    Filter::Blocked => i.status == "open" && !self.board.ready(i),
                    Filter::Active => i.status == "in_progress",
                    Filter::Waiting => i.status == "waiting",
                    Filter::Done => i.status == "done",
                };
                matches_status
                    && self
                        .within
                        .as_ref()
                        .is_none_or(|m| self.board.membership.get(&i.id) == Some(m))
                    && (i.title.to_lowercase().contains(&text)
                        || i.id.to_lowercase().contains(&text))
            })
            .collect();
        let current = matches
            .iter()
            .copied()
            .find(|i| i.id == self.selected)
            .or_else(|| matches.first().copied());
        let mut list = div().flex().flex_col().gap_1();
        for i in &matches {
            let id = i.id.clone();
            let selected = current.is_some_and(|c| c.id == i.id);
            let state = if self.board.ready(i) {
                "ready"
            } else {
                &i.status
            };
            list = list.child(
                div()
                    .id(SharedString::from(id.clone()))
                    .p_2()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(if selected { ACCENT } else { BORDER }))
                    .bg(rgb(if selected { 0xe6f2ea } else { 0xffffff }))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0xe6f2ea)))
                    .child(i.title.clone())
                    .child(
                        row()
                            .child(status(state))
                            .child(caption(format!("P{}", i.priority))),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = id.clone();
                        cx.notify();
                    })),
            );
        }
        let default_m = self
            .within
            .clone()
            .or_else(|| self.board.milestones.first().map(|m| m.id.clone()))
            .unwrap_or_default();
        let detail = current
            .map(|i| self.issue_detail(i, cx))
            .unwrap_or_else(|| card().child("No matching issues."));
        panel
            .child(self.edit_button("New draft issue", Editor::Draft(default_m), cx))
            .child(columns(list, detail))
    }

    fn milestones(&self, cx: &Context<Self>) -> Div {
        let mut list = div().flex().flex_col().gap_2();
        let current = self
            .board
            .milestones
            .iter()
            .find(|m| m.id == self.selected)
            .or_else(|| self.board.milestones.first());
        for m in &self.board.milestones {
            list = list.child(self.link(
                Page::Milestones,
                &m.id,
                m.title.clone(),
                format!("m-{}", m.id),
                cx,
            ));
        }
        let Some(m) = current else {
            return card().child("No milestones in this store.");
        };
        let mut detail = card()
            .child(caption(m.id.clone()))
            .child(heading(m.title.clone()))
            .child(section("Exit test", &m.exit_test))
            .child(self.edit_button("Edit milestone", Editor::Milestone(m.clone()), cx));
        let id = m.id.clone();
        let members: Vec<_> = self
            .board
            .issues
            .iter()
            .filter(|i| self.board.membership.get(&i.id) == Some(&id))
            .collect();
        let done = members.iter().filter(|i| i.status == "done").count();
        detail = detail.child(button(
            "show-members",
            format!("Browse {} issues · {done} done", members.len()),
            false,
            cx,
            move |this, w, cx| {
                this.go(Page::Issues, String::new(), w, cx);
                this.within = Some(id.clone());
            },
        ));
        for i in members {
            detail = detail.child(self.link(
                Page::Issues,
                &i.id,
                format!("{}  ·  {}", i.title, i.status),
                format!("member-{}", i.id),
                cx,
            ));
        }
        columns(list, detail)
    }

    fn decisions(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut list = div().flex().flex_col().gap_2();
        let current = self
            .board
            .decisions
            .iter()
            .find(|d| d.name == self.selected)
            .or_else(|| self.board.decisions.first());
        for d in &self.board.decisions {
            list = list.child(self.link(
                Page::Decisions,
                &d.name,
                d.title.clone(),
                format!("d-{}", d.name),
                cx,
            ));
        }
        let mut panel = div().flex().flex_col().gap_3().child(self.edit_button(
            "Propose a decision",
            Editor::Proposal(None),
            cx,
        ));
        let Some(d) = current else {
            return panel.child(
                card()
                    .child(heading("No decisions loaded"))
                    .child(caption(self.stores.adrs.display().to_string())),
            );
        };
        let mut detail = card()
            .child(caption(d.name.clone()))
            .child(heading(d.title.clone()))
            .child(status(&d.status));
        if d.status == "proposed" {
            detail = detail.child(
                row()
                    .child(self.edit_button("Edit proposal", Editor::Proposal(Some(d.clone())), cx))
                    .child(self.edit_button("Accept", Editor::Decide(d.clone(), true), cx))
                    .child(self.edit_button("Reject", Editor::Decide(d.clone(), false), cx)),
            );
        }
        for (key, value) in [
            ("Proposed", &d.proposed_on),
            ("Decided by", &d.decided_by),
            ("Decision date", &d.decided_on),
            ("Evidence", &d.decision_ref),
        ] {
            if !value.is_empty() {
                detail = detail.child(section(key, value));
            }
        }
        let body_id = SharedString::from(format!("markdown-{}", d.name));
        detail =
            detail.child(TextView::markdown(body_id, d.body.clone(), window, cx).selectable(true));
        let mut links = card().child(heading("Connections"));
        let mut count = 0;
        for e in &self.board.decision_edges {
            let (direction, target) = if e.source == d.name {
                ("→", &e.target)
            } else if e.target == d.name {
                ("←", &e.source)
            } else {
                continue;
            };
            links = links.child(self.link(
                Page::Decisions,
                target,
                format!("{direction} {} · {target}", e.kind),
                format!("{direction}-{}-{target}", e.kind),
                cx,
            ));
            count += 1;
        }
        for id in &d.issue_ids {
            if self.board.issue(id).is_some() {
                links = links.child(self.link(
                    Page::Issues,
                    id,
                    format!("Issue · {id}"),
                    format!("related-{id}"),
                    cx,
                ));
            } else {
                links = links.child(caption(format!("Unavailable issue · {id}")));
            }
            count += 1;
        }
        if count == 0 {
            links = links.child(caption("No linked decisions or issues."));
        }
        panel = panel.child(columns(
            list,
            div().flex().flex_col().gap_3().child(detail).child(links),
        ));
        panel
    }
}

fn columns(list: Div, detail: Div) -> Div {
    div()
        .flex()
        .items_start()
        .gap_3()
        .child(
            div()
                .id("record-list")
                .overflow_y_scroll()
                .max_h(px(580.))
                .w(px(245.))
                .flex_shrink_0()
                .pr_1()
                .child(list),
        )
        .child(div().flex_1().min_w_0().child(detail))
}

impl Render for Desk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut nav = row();
        for (page, name) in [
            (Page::Overview, "Overview"),
            (Page::Issues, "Issues"),
            (Page::Milestones, "Milestones"),
            (Page::Decisions, "Decisions"),
        ] {
            if self.form.is_none() {
                nav = nav.child(button(
                    name,
                    name,
                    self.page == page,
                    cx,
                    move |this, w, cx| this.go(page, String::new(), w, cx),
                ));
            }
        }
        let mut top = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .p_4()
            .border_b_1()
            .border_color(rgb(BORDER))
            .bg(rgb(0xffffff))
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("Project Desk"),
            )
            .child(nav);
        if self.busy {
            top = top.child(caption("Syncing…"));
        } else if self.form.is_none() {
            top = top.child(button("refresh", "Refresh", false, cx, |this, _, cx| {
                this.sync(None, cx)
            }));
        }
        let mut content = div()
            .id(("content", self.page as usize))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_4();
        for w in &self.board.warnings {
            content = content.child(div().text_color(rgb(0x885a12)).child(w.clone()));
        }
        if !self.message.is_empty() {
            content = content.child(
                div()
                    .mb_2()
                    .text_color(rgb(INK))
                    .child(self.message.clone()),
            );
        }
        if let Some(form) = &self.form {
            let mut body = card().child(form.render());
            if !self.busy {
                body = body.child(
                    row()
                        .child(button(
                            "submit",
                            form.submit_label(),
                            true,
                            cx,
                            |this, _, cx| {
                                let Some(form) = &this.form else {
                                    return;
                                };
                                match form.change(cx) {
                                    Ok(edit) => this.sync(Some(edit), cx),
                                    Err(e) => {
                                        this.message = e.to_string();
                                        cx.notify();
                                    }
                                }
                            },
                        ))
                        .child(button("cancel", "Cancel", false, cx, |this, _, cx| {
                            this.form = None;
                            this.message.clear();
                            cx.notify();
                        })),
                );
            }
            content = content.child(body);
        } else {
            content = content.child(match self.page {
                Page::Overview => self.overview(cx),
                Page::Issues => self.issues(cx),
                Page::Milestones => self.milestones(cx),
                Page::Decisions => self.decisions(window, cx),
            });
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(PAPER))
            .text_color(rgb(INK))
            .text_sm()
            .child(top)
            .child(content)
            .child(
                div()
                    .px_4()
                    .py_1()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(caption(format!(
                        "{}   ·   {}",
                        self.stores.actor,
                        self.stores.issues.display()
                    ))),
            )
    }
}
