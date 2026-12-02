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

impl Library {
    /// Only the current pack's routes are eligible, including after a curriculum upgrade.
    pub async fn practice_matches(&self, routes: Vec<PracticeRoute>) -> Result<Vec<PracticeMatch>> {
        self.dispatch(move |repo| {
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
                    let rows =
                        engine.query(include_str!("../queries/practice_match.cypher"), &params)?;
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
