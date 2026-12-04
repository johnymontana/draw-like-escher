//! Match the installed projects and their prerequisite lessons to actual learner evidence.
use crate::{Attempt, Library, decode_attempts, model::validate_id};
use anyhow::Result;
use serde_json::json;

#[derive(Clone, Debug)]
pub struct PracticeRoute {
    pub project: String,
    pub lesson: String,
    pub skill: String,
}

#[derive(Clone, Debug)]
pub struct PracticeMatch {
    pub route: PracticeRoute,
    pub earlier: Attempt,
}

/// An exercise of the installed curriculum whose drawings are never skill evidence, such as a
/// format 2 drill step: it counts repetitions and has no check of its own.
#[derive(Clone, Debug)]
pub struct NotEvidence {
    pub lesson: String,
    pub exercise: String,
}

impl Library {
    /// Only the current pack's routes are eligible, including after a curriculum upgrade.
    pub async fn practice_matches(&self, routes: Vec<PracticeRoute>) -> Result<Vec<PracticeMatch>> {
        self.practice_matches_excluding(routes, Vec::new()).await
    }

    /// As [`Library::practice_matches`], but a drawing of one of the `excluded` exercises, in
    /// any lesson version, never counts as the earlier evidence for a route.
    pub async fn practice_matches_excluding(
        &self,
        routes: Vec<PracticeRoute>,
        excluded: Vec<NotEvidence>,
    ) -> Result<Vec<PracticeMatch>> {
        self.dispatch(move |repo| {
            // The engine takes text parameters, not lists: the keys travel space-separated,
            // and a slug never holds a space or a slash.
            let mut keys = Vec::with_capacity(excluded.len());
            for e in &excluded {
                validate_id(&e.lesson)?;
                validate_id(&e.exercise)?;
                keys.push(format!("{}/{}", e.lesson, e.exercise));
            }
            repo.engine()?.transaction(|engine| {
                let mut matches = Vec::new();
                for route in routes {
                    for id in [&route.project, &route.lesson, &route.skill] {
                        validate_id(id)?;
                    }
                    let params = [
                        ("project", json!(route.project)),
                        ("lesson", json!(route.lesson)),
                        ("skill", json!(route.skill)),
                    ];
                    engine.query(
                        "MERGE (p:Project {id:$project}) MERGE (u:PracticeUnit {id:$lesson}) \
                         MERGE (s:Skill {id:$skill}) MERGE (p)-[:REQUIRES_UNIT]->(u) \
                         MERGE (u)-[:TEACHES]->(s) MERGE (p)-[:USES]->(s) RETURN p.id",
                        &params,
                    )?;
                    let [project, lesson, skill] = params;
                    let rows = engine.query(
                        include_str!("../queries/practice_match.cypher"),
                        &[project, lesson, skill, ("excluded", json!(keys.join(" ")))],
                    )?;
                    if let Some(earlier) = decode_attempts(rows)?.pop() {
                        matches.push(PracticeMatch { route, earlier });
                    }
                }
                matches.sort_by(|a, b| {
                    b.earlier
                        .captured_at_ms
                        .cmp(&a.earlier.captured_at_ms)
                        .then_with(|| a.route.lesson.cmp(&b.route.lesson))
                        .then_with(|| a.route.skill.cmp(&b.route.skill))
                });
                Ok(matches)
            })
        })
        .await
    }
}

impl Library {
    /// A revisit is offered on request and never alters a lesson's saved position.
    pub async fn practice_revisit(&self, before_ms: i64) -> Result<Option<Attempt>> {
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (a:Attempt)-[:TRIED]->(:ExerciseVersion) WHERE a.captured_at_ms <= $before \
                 RETURN a.payload AS payload ORDER BY a.captured_at_ms DESC, a.id LIMIT 1",
                &[("before", json!(before_ms))],
            )?;
            Ok(decode_attempts(rows)?.pop())
        })
        .await
    }
}
