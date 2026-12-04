//! A saved suggestion is separate from learner judgment and skill evidence.
use super::{Library, Uuid};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedReview {
    pub id: Uuid,
    pub attempt: Uuid,
    pub lesson: String,
    pub version: u32,
    pub criterion: String,
    pub model: String,
    pub weights_hash: String,
    pub projector_hash: String,
    pub matching_reference: bool,
    pub intent: String,
    pub observation: String,
    pub experiment: String,
    pub check: String,
}

fn valid_hash(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl Library {
    pub async fn keep_review(&self, review: SavedReview) -> Result<()> {
        self.dispatch(move |repo| {
            ensure!(!review.id.is_nil() && !review.attempt.is_nil(), "Choose a saved drawing");
            let fields = [&review.model, &review.observation, &review.experiment, &review.check];
            ensure!(review.version > 0 && fields.iter().all(|s| !s.trim().is_empty()), "Incomplete review");
            ensure!(valid_hash(&review.weights_hash) && valid_hash(&review.projector_hash), "Invalid model identity");
            let criterion = format!("{}/{}/{}", review.lesson, review.version, review.criterion);
            let params = [
                ("attempt", json!(review.attempt)), ("criterion", json!(criterion)),
                ("id", json!(review.id)), ("payload", json!(serde_json::to_string(&review)?)),
            ];
            repo.engine()?.transaction(|engine| {
                let rows = engine.query(
                    "MATCH (a:Attempt {id:$attempt})-[:HAS_EVIDENCE]->(:Judgment)-[:AGAINST]->(c:CriterionVersion {key:$criterion})
                     MERGE (r:CoachReview {id:$id}) ON CREATE SET r.payload=$payload
                     WITH a,c,r WHERE r.payload=$payload
                     MERGE (a)-[:KEPT_REVIEW]->(r) MERGE (r)-[:ABOUT]->(c) RETURN r.id",
                    &params,
                )?;
                ensure!(rows.len()==1, "This suggestion conflicts with the selected study or criterion");
                Ok(())
            })
        }).await
    }
    pub async fn kept_reviews(&self, attempt: Uuid) -> Result<Vec<SavedReview>> {
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (:Attempt {id:$attempt})-[:KEPT_REVIEW]->(r:CoachReview) RETURN r.payload ORDER BY r.id",
                &[("attempt", json!(attempt))],
            )?;
            rows.into_iter().map(|row| Ok(serde_json::from_str(&row)?)).collect()
        }).await
    }
    pub async fn review_revisions(&self, id: Uuid) -> Result<Vec<super::Attempt>> {
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (:CoachReview {id:$id})-[:FOLLOWED_BY]->(a:Attempt) RETURN a.payload ORDER BY a.captured_at_ms,a.id",
                &[("id", json!(id))],
            )?;
            super::decode_attempts(rows)
        }).await
    }
    /// A later study answers a kept review when it was judged by the same check: the same
    /// lesson, criterion ID, skill and prompt, even when a later lesson version only changed
    /// pictures or step wording and so pinned it to another CriterionVersion.
    pub async fn link_review_revision(&self, review: Uuid, revision: Uuid) -> Result<()> {
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (a:Attempt)-[:KEPT_REVIEW]->(r:CoachReview {id:$review})-[:ABOUT]->(c:CriterionVersion),
                       (a)-[:TRIED]->(ae:ExerciseVersion),
                       (v:Attempt {id:$revision})-[:HAS_EVIDENCE]->(:Judgment)-[:AGAINST]->(d:CriterionVersion),
                       (v)-[:TRIED]->(ve:ExerciseVersion)
                 WHERE a.id <> v.id AND a.captured_at_ms <= v.captured_at_ms
                   AND ve.lesson_id = ae.lesson_id AND d.criterion_id = c.criterion_id
                   AND d.skill_id = c.skill_id AND d.prompt = c.prompt
                 MERGE (r)-[:FOLLOWED_BY]->(v) RETURN v.id",
                &[("review", json!(review)), ("revision", json!(revision))],
            )?;
            ensure!(rows.len()==1, "Select a later study of this criterion");
            Ok(())
        }).await
    }
}

/// Reflection is recorded before a comparison is revealed. Both input studies
/// and the later criterion must still be present when the learner presses Keep.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevisionNote {
    pub id: Uuid,
    pub earlier: Uuid,
    pub later: Uuid,
    pub skill: String,
    pub criterion_key: String,
    pub reflection: String,
    pub comparison: String,
    /// The authored check has no model provenance.
    pub model: Option<String>,
    pub model_artifacts: Option<[String; 2]>,
}

impl Library {
    pub async fn keep_revision_note(&self, note: RevisionNote) -> Result<()> {
        self.dispatch(move |repo| {
            ensure!(
                !note.id.is_nil() && note.earlier != note.later &&
                !note.reflection.trim().is_empty() && !note.comparison.trim().is_empty(),
                "Choose two studies and describe what changed"
            );
            ensure!(note.model.is_some() == note.model_artifacts.is_some(), "Incomplete model provenance");
            if let Some(model) = &note.model {
                ensure!(!model.trim().is_empty(), "Missing model identity");
            }
            if let Some(hashes) = &note.model_artifacts {
                ensure!(hashes.iter().all(|h| valid_hash(h)), "Invalid model checksums");
            }
            let params = [
                ("earlier", json!(note.earlier)), ("later", json!(note.later)),
                ("skill", json!(note.skill)), ("key", json!(note.criterion_key)),
                ("id", json!(note.id)), ("payload", json!(serde_json::to_string(&note)?)),
            ];
            repo.engine()?.transaction(|engine| {
                let rows = engine.query(include_str!("../queries/keep_revision_note.cypher"), &params)?;
                ensure!(rows.len()==1, "The selected studies, skill or versioned criterion disagree with this comparison");
                Ok(())
            })
        }).await
    }

    pub async fn revision_notes(&self, earlier: Uuid, later: Uuid) -> Result<Vec<RevisionNote>> {
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (:Attempt {id:$earlier})<-[:EARLIER_STUDY]-(r:RevisionNote)-[:LATER_STUDY]->(:Attempt {id:$later})
                 RETURN r.payload ORDER BY r.id",
                &[("earlier", json!(earlier)), ("later", json!(later))],
            )?;
            rows.into_iter().map(|row| Ok(serde_json::from_str(&row)?)).collect()
        }).await
    }
}
