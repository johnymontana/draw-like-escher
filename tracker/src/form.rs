use crate::{
    model::*,
    store::{Change, IssueAction},
};
use anyhow::{Context as _, Result};
use gpui::{prelude::*, *};
use gpui_component::input::{Input, InputState};

#[derive(Clone)]
pub enum Editor {
    Issue(Issue, IssueAction),
    Dependency(String, bool),
    Draft(String),
    Definition(Issue, String),
    Milestone(Milestone),
    Proposal(Option<Decision>),
    Decide(Decision, bool),
}

pub struct Form {
    editor: Editor,
    fields: Vec<(&'static str, Entity<InputState>, bool)>,
}

impl Editor {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Issue(_, action) => match action {
                IssueAction::Save => "Edit issue",
                IssueAction::Claim => "Claim issue",
                IssueAction::Publish => "Publish draft",
                IssueAction::Park => "Wait for an external condition",
                IssueAction::Release => "Release claim",
                IssueAction::Complete => "Complete issue",
                IssueAction::Resume => "Resume issue",
            },
            Self::Dependency(_, true) => "Add prerequisite",
            Self::Dependency(_, false) => "Remove prerequisite",
            Self::Draft(_) => "New draft issue",
            Self::Definition(..) => "Edit issue definition",
            Self::Milestone(_) => "Edit milestone",
            Self::Proposal(None) => "Propose a decision",
            Self::Proposal(Some(_)) => "Edit proposal",
            Self::Decide(_, true) => "Accept decision",
            Self::Decide(_, false) => "Reject proposal",
        }
    }
}

impl Form {
    pub fn submit_label(&self) -> &'static str {
        match &self.editor {
            Editor::Issue(_, IssueAction::Save)
            | Editor::Definition(..)
            | Editor::Proposal(Some(_))
            | Editor::Milestone(_) => "Save changes",
            _ => self.editor.title(),
        }
    }

    pub fn new(editor: Editor, window: &mut Window, cx: &mut App) -> Self {
        let mut specs = Vec::new();
        match &editor {
            Editor::Issue(i, action) => {
                let note = match action {
                    IssueAction::Resume => "How was the waiting condition resolved?",
                    IssueAction::Complete => "Verification evidence",
                    IssueAction::Park => "Reason and wake-up condition",
                    _ => "Handoff note",
                };
                specs.extend([
                    (note, i.note.clone(), true),
                    ("Branch or integrated result", i.work_ref.clone(), false),
                    (
                        "Priority (1 highest, 3 lowest)",
                        i.priority.to_string(),
                        false,
                    ),
                ]);
            }
            Editor::Dependency(_, _) => specs.push(("Prerequisite issue ID", String::new(), false)),
            Editor::Draft(m) => specs.extend([
                ("Title", String::new(), false),
                ("Scope", String::new(), true),
                ("Acceptance criteria", String::new(), true),
                ("Milestone ID", m.clone(), false),
            ]),
            Editor::Definition(i, m) => specs.extend([
                ("Title", i.title.clone(), false),
                ("Scope", i.scope.clone(), true),
                ("Acceptance criteria", i.acceptance.clone(), true),
                ("Milestone ID", m.clone(), false),
            ]),
            Editor::Milestone(m) => specs.extend([
                ("Title", m.title.clone(), false),
                ("Exit test", m.exit_test.clone(), true),
            ]),
            Editor::Proposal(old) => {
                let d = old.clone().unwrap_or_default();
                specs.extend([
                    ("Title", d.title, false),
                    ("Decision body (Markdown)", d.body, true),
                    (
                        "Linked issue IDs (comma separated)",
                        d.issue_ids.join(", "),
                        false,
                    ),
                ]);
            }
            Editor::Decide(_, accept) => {
                specs.push(("Decision evidence or review reference", String::new(), true));
                if *accept {
                    specs.push((
                        "Supersedes accepted ADR ID (optional)",
                        String::new(),
                        false,
                    ));
                }
            }
        }
        let fields = specs
            .into_iter()
            .map(|(label, value, multi)| {
                let state = cx.new(|cx| {
                    let input = InputState::new(window, cx).default_value(value);
                    if multi {
                        input.multi_line(true).rows(5)
                    } else {
                        input
                    }
                });
                (label, state, multi)
            })
            .collect();
        Self { editor, fields }
    }

    pub fn render(&self) -> Div {
        let mut panel = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(super::ui::heading(self.editor.title()));
        for (label, state, multi) in &self.fields {
            let input = Input::new(state);
            panel = panel.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(super::ui::caption(*label))
                    .child(if *multi { input.h(px(120.)) } else { input }),
            );
        }
        panel
    }

    pub fn change(&self, cx: &App) -> Result<Change> {
        let get = |n: usize| self.fields[n].1.read(cx).value().trim().to_owned();
        Ok(match &self.editor {
            Editor::Issue(i, action) => Change::Issue {
                issue: i.clone(),
                action: *action,
                note: get(0),
                work_ref: get(1),
                priority: get(2)
                    .parse()
                    .context("Priority must be an integer from 1 to 3")?,
            },
            Editor::Dependency(id, add) => Change::Dependency {
                id: id.clone(),
                other: get(0),
                add: *add,
            },
            Editor::Draft(_) => Change::DraftIssue {
                title: get(0),
                scope: get(1),
                acceptance: get(2),
                milestone: get(3),
            },
            Editor::Definition(i, m) => Change::Definition {
                original: i.clone(),
                old_milestone: m.clone(),
                title: get(0),
                scope: get(1),
                acceptance: get(2),
                milestone: get(3),
            },
            Editor::Milestone(m) => Change::Milestone {
                old: m.clone(),
                title: get(0),
                exit: get(1),
            },
            Editor::Proposal(d) => Change::Proposal {
                original: d.clone(),
                title: get(0),
                body: get(1),
                issues: get(2),
            },
            Editor::Decide(d, accept) => Change::Decide {
                proposal: d.clone(),
                accept: *accept,
                reference: get(0),
                supersedes: if *accept { get(1) } else { String::new() },
            },
        })
    }
}
