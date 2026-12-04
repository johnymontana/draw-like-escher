use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Issue {
    pub id: String,
    pub title: String,
    pub status: String,
    pub scope: String,
    pub acceptance: String,
    pub source: String,
    pub surface: String,
    pub needs: String,
    pub priority: i64,
    pub owner: String,
    pub claim: String,
    pub work_ref: String,
    pub note: String,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Milestone {
    pub id: String,
    pub title: String,
    pub exit_test: String,
    pub sequence: i64,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Decision {
    pub name: String,
    pub title: String,
    pub status: String,
    pub body: String,
    pub proposed_on: String,
    pub decided_by: String,
    pub decided_on: String,
    pub decision_ref: String,
    pub issue_ids: Vec<String>,
}

#[derive(Clone, Deserialize)]
pub struct Edge {
    pub source: String,
    pub target: String,
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Sample {
    pub day: String,
    pub remaining: usize,
}

#[derive(Default)]
pub struct Board {
    pub issues_loaded: bool,
    pub issues: Vec<Issue>,
    pub milestones: Vec<Milestone>,
    pub edges: Vec<Edge>,
    pub membership: HashMap<String, String>,
    pub decisions: Vec<Decision>,
    pub decision_edges: Vec<Edge>,
    pub samples: Vec<Sample>,
    pub warnings: Vec<String>,
}

impl Board {
    pub fn issue(&self, id: &str) -> Option<&Issue> {
        self.issues.iter().find(|i| i.id == id)
    }

    pub fn ready(&self, i: &Issue) -> bool {
        i.status == "open"
            && i.claim.is_empty()
            && self
                .edges
                .iter()
                .filter(|e| e.source == i.id && e.kind == "DEPENDS_ON")
                .all(|e| self.issue(&e.target).is_some_and(|p| p.status == "done"))
    }

    pub fn milestone_members<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Issue> {
        self.issues
            .iter()
            .filter(move |issue| self.membership.get(&issue.id).is_some_and(|m| m == id))
    }

    pub fn remaining(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| !matches!(i.status.as_str(), "done" | "cancelled"))
            .count()
    }
}

pub fn milestone_progress<'a>(members: impl Iterator<Item = &'a Issue>) -> String {
    let mut done = 0;
    let mut remaining = 0;
    let mut cancelled = 0;
    for issue in members {
        match issue.status.as_str() {
            "done" => done += 1,
            "cancelled" => cancelled += 1,
            _ => remaining += 1,
        }
    }
    let active = done + remaining;
    let mut summary = if active > 0 {
        format!("{done} / {active} done")
    } else if cancelled > 0 {
        "No active issues".into()
    } else {
        "No issues".into()
    };
    if remaining > 0 {
        summary.push_str(&format!(" · {remaining} remaining"));
    }
    if cancelled > 0 {
        summary.push_str(&format!(" · {cancelled} cancelled"));
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn milestone_progress_discloses_cancelled_members_and_counts_work_remaining() {
        let mut board = Board::default();
        for (index, (milestone, status)) in [
            ("finished", "done"),
            ("finished", "done"),
            ("finished", "cancelled"),
            ("partial", "done"),
            ("partial", "in_progress"),
            ("partial", "waiting"),
            ("partial", "cancelled"),
            ("withdrawn", "cancelled"),
        ]
        .into_iter()
        .enumerate()
        {
            let id = format!("I-{index}");
            board.membership.insert(id.clone(), milestone.into());
            board.issues.push(Issue {
                id,
                status: status.into(),
                ..Default::default()
            });
        }

        let progress = |id| milestone_progress(board.milestone_members(id));
        assert_eq!(progress("finished"), "2 / 2 done · 1 cancelled");
        assert_eq!(
            progress("partial"),
            "1 / 3 done · 2 remaining · 1 cancelled"
        );
        assert_eq!(progress("withdrawn"), "No active issues · 1 cancelled");
        assert_eq!(progress("empty"), "No issues");
        assert_eq!(board.milestone_members("finished").count(), 3);
        assert_eq!(board.remaining(), 2);
    }
}
