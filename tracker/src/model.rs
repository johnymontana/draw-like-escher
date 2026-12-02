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

    pub fn remaining(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| !matches!(i.status.as_str(), "done" | "cancelled"))
            .count()
    }
}
