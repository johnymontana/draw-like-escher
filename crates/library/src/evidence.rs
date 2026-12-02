use crate::{Attempt, Outcome, PracticeMode};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillEvidence {
    pub skill_id: String,
    pub practiced: Vec<Attempt>,
    pub independent: Vec<Attempt>,
    pub across_projects: Vec<Attempt>,
    pub pending: Vec<Attempt>,
}

/// The capture view attaches one authored project ID per workshop. A foundation
/// can have useful evidence without belonging to any project.
pub(crate) fn group(attempts: Vec<Attempt>) -> Vec<SkillEvidence> {
    let mut by_skill: BTreeMap<String, Vec<Attempt>> = BTreeMap::new();
    for attempt in attempts {
        by_skill
            .entry(attempt.skill_id.clone())
            .or_default()
            .push(attempt);
    }
    by_skill
        .into_iter()
        .map(|(skill_id, attempts)| {
            let mut evidence = SkillEvidence {
                skill_id,
                ..Default::default()
            };
            let mut projects = HashSet::new();
            let mut independent_project = false;
            for a in &attempts {
                if a.mode == PracticeMode::Guided {
                    evidence.practiced.push(a.clone());
                }
                if a.judgment.outcome != Outcome::Observed {
                    evidence.pending.push(a.clone());
                    continue;
                }
                if let Some(project) = &a.project_id {
                    projects.insert(project);
                    independent_project |= a.mode == PracticeMode::Independent;
                }
                if a.mode == PracticeMode::Independent {
                    evidence.independent.push(a.clone());
                }
            }
            if independent_project && projects.len() >= 2 {
                evidence.across_projects = attempts
                    .into_iter()
                    .filter(|a| a.judgment.outcome == Outcome::Observed && a.project_id.is_some())
                    .collect();
            }
            evidence
        })
        .collect()
}
