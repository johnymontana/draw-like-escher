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

/// A practice-only exercise identity used to classify drawings saved before this
/// designation was captured on each drawing.
#[derive(Clone, Debug)]
pub struct NotEvidence {
    pub lesson: String,
    pub version: Option<u32>,
    pub exercise: String,
}

impl NotEvidence {
    pub fn classifies(attempt: &Attempt, excluded: &[Self]) -> bool {
        attempt.practice_only.unwrap_or_else(|| {
            excluded.iter().any(|key| {
                key.lesson == attempt.lesson_id
                    && key.version.is_none_or(|version| version == attempt.version)
                    && key.exercise == attempt.exercise_id
            })
        })
    }

    pub(super) fn keys(excluded: &[Self]) -> Result<String> {
        // A curriculum slug cannot contain a space or slash.
        let mut keys = Vec::with_capacity(excluded.len());
        for e in excluded {
            validate_id(&e.lesson)?;
            validate_id(&e.exercise)?;
            let key = match e.version {
                Some(version) => {
                    anyhow::ensure!(version > 0, "Lesson version must be positive");
                    format!("{}/{version}/{}", e.lesson, e.exercise)
                }
                None => format!("{}/{}", e.lesson, e.exercise),
            };
            keys.push(key);
        }
        Ok(keys.join(" "))
    }
}

impl Library {
    /// Only the current pack's routes are eligible, including after a curriculum upgrade.
    pub async fn practice_matches(&self, routes: Vec<PracticeRoute>) -> Result<Vec<PracticeMatch>> {
        self.practice_matches_excluding(routes, Vec::new()).await
    }

    /// Exclude captured practice-only drawings and apply the supplied exercise
    /// identities to older drawings without a captured designation.
    pub async fn practice_matches_excluding(
        &self,
        routes: Vec<PracticeRoute>,
        excluded: Vec<NotEvidence>,
    ) -> Result<Vec<PracticeMatch>> {
        self.dispatch(move |repo| {
            let keys = NotEvidence::keys(&excluded)?;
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
                        &[project, lesson, skill, ("excluded", json!(keys))],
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
                "MATCH (a:Attempt)-[:TRIED]->(:ExerciseVersion) WHERE a.captured_at_ms <= $before AND NOT coalesce(a.practice_only, false) \
                 RETURN a.payload AS payload ORDER BY a.captured_at_ms DESC, a.id LIMIT 1",
                &[("before", json!(before_ms))],
            )?;
            Ok(decode_attempts(rows)?.pop())
        })
        .await
    }
}

/// The independent exercise a learner can return to after finishing its guided lesson.
/// Days are local calendar ordinals supplied by the studio, so a clock change does not
/// shorten the practice interval.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReturnPractice {
    pub lesson: String,
    pub exercise: String,
    pub finished_day: i32,
}

impl ReturnPractice {
    /// An independent drawing already saved for this invitation answers it, even while the
    /// learner has yet to review its check. Only an observed judgment earns skill evidence.
    pub fn answered_by(&self, drawing: &Attempt) -> bool {
        drawing.lesson_id == self.lesson
            && drawing.exercise_id == self.exercise
            && drawing.mode == crate::PracticeMode::Independent
            && drawing.practice_only != Some(true)
    }

    fn key(&self) -> String {
        format!("{}/{}", self.lesson, self.exercise)
    }
}

impl Library {
    /// The first completed guided pass anchors three invitations. Reopening its close never
    /// restarts the schedule. Authors give a meaningfully changed exercise a new stable id.
    pub async fn finish_for_return(&self, practice: ReturnPractice) -> Result<()> {
        validate_id(&practice.lesson)?;
        validate_id(&practice.exercise)?;
        self.dispatch(move |repo| {
            crate::one(repo.engine()?.query(
                "MERGE (r:ReturnPractice {key:$key}) ON CREATE SET r.finished_day=$day, r.payload=$payload RETURN r.key",
                &[("key", json!(practice.key())), ("day", json!(practice.finished_day)),
                  ("payload", json!(serde_json::to_string(&practice)?))],
            )?)?;
            Ok(())
        }).await
    }

    /// Completed guided exercises, including those with no notebook entry or photograph.
    pub async fn guided_finishes(&self) -> Result<Vec<ReturnPractice>> {
        self.dispatch(|repo| {
            repo.engine()?
                .query(
                    "MATCH (r:ReturnPractice) RETURN r.payload ORDER BY r.key",
                    &[],
                )?
                .into_iter()
                .map(|row| Ok(serde_json::from_str(&row)?))
                .collect()
        })
        .await
    }

    /// Only invitations for today are shown. Missed intervals leave no backlog.
    pub async fn due_returns(&self, today: i32) -> Result<Vec<ReturnPractice>> {
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (r:ReturnPractice) WHERE ($today - r.finished_day) IN [1,3,7] AND (r.skipped_day IS NULL OR r.skipped_day <> $today) RETURN r.payload ORDER BY r.finished_day, r.key",
                &[("today", json!(today))],
            )?;
            rows.into_iter().map(|row| Ok(serde_json::from_str(&row)?)).collect()
        }).await
    }

    pub async fn skip_return(&self, practice: ReturnPractice, today: i32) -> Result<()> {
        self.dispatch(move |repo| {
            repo.engine()?.query(
                "MATCH (r:ReturnPractice {key:$key}) WHERE ($day - r.finished_day) IN [1,3,7] SET r.skipped_day=$day RETURN r.key",
                &[("key", json!(practice.key())), ("day", json!(today))],
            )?;
            Ok(())
        }).await
    }
}
