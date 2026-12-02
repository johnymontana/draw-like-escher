use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
pub use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PracticeMode {
    Guided,
    Independent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JudgmentSource {
    SelfReview,
    ReaderTest,
    GeometricCheck,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Observed,
    Uncertain,
    Unreviewed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Judgment {
    pub source: JudgmentSource,
    pub outcome: Outcome,
    pub observation: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaRef {
    pub digest: String,
    pub relative_path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub id: Uuid,
    pub captured_at_ms: i64,
    pub lesson_id: String,
    pub version: u32,
    pub exercise_id: String,
    pub criterion_id: String,
    pub criterion_prompt: String,
    pub skill_id: String,
    pub mode: PracticeMode,
    pub caption: String,
    pub paper_page: Option<String>,
    pub project_id: Option<String>,
    pub media: Option<MediaRef>,
    pub judgment: Judgment,
}

pub(crate) fn validate_id(id: &str) -> Result<()> {
    ensure!(
        id.starts_with(|ch: char| ch.is_ascii_lowercase())
            && id.split('-').all(|s| !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())),
        "Invalid curriculum ID {id:?}"
    );
    Ok(())
}

impl Attempt {
    pub(crate) fn validate(&self) -> Result<()> {
        for id in [
            &self.lesson_id,
            &self.exercise_id,
            &self.criterion_id,
            &self.skill_id,
        ] {
            validate_id(id)?;
        }
        if let Some(project_id) = &self.project_id {
            validate_id(project_id)?;
        }
        ensure!(!self.id.is_nil(), "A drawing requires a unique ID");
        ensure!(self.version > 0, "Lesson version must be positive");
        ensure!(
            !self.criterion_prompt.trim().is_empty(),
            "Missing criterion prompt"
        );
        if self.judgment.outcome == Outcome::Observed {
            ensure!(
                !self.judgment.observation.trim().is_empty(),
                "Record the observation for this check"
            );
        }
        if let Some(media) = &self.media {
            media.validate()?;
        }
        Ok(())
    }
}

impl MediaRef {
    pub(crate) fn validate(&self) -> Result<()> {
        ensure!(
            self.digest.len() == 64
                && self
                    .digest
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "Invalid SHA-256 image digest"
        );
        ensure!(
            ["png", "jpg"]
                .iter()
                .any(|ext| self.relative_path == format!("media/{}.{ext}", self.digest)),
            "Invalid library image path"
        );
        Ok(())
    }
}

/// Explicitly confirmed save intent. The transient original path is removed
/// when the desk acknowledges the committed drawing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingSave {
    pub attempt: Attempt,
    #[serde(with = "path_bytes")]
    pub photo: Option<std::path::PathBuf>,
}

// Linux and macOS file names may contain bytes that are not UTF-8.
mod path_bytes {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::ffi::OsString;
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    use std::path::PathBuf;

    pub fn serialize<S: Serializer>(path: &Option<PathBuf>, out: S) -> Result<S::Ok, S::Error> {
        path.as_ref()
            .map(|p| p.as_os_str().as_bytes())
            .serialize(out)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<Option<PathBuf>, D::Error> {
        Ok(Option::<Vec<u8>>::deserialize(input)?
            .map(|bytes| PathBuf::from(OsString::from_vec(bytes))))
    }
}

/// A learner may resume a paper exercise before saving an attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumePoint {
    pub lesson_id: String,
    pub version: u32,
    pub exercise_id: String,
}

impl ResumePoint {
    pub(crate) fn validate(&self) -> Result<()> {
        validate_id(&self.lesson_id)?;
        validate_id(&self.exercise_id)?;
        ensure!(self.version > 0, "Lesson version must be positive");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::validate_id;

    #[test]
    fn graph_id_components_follow_the_lesson_slug_grammar() {
        for id in ["map", "negative-space", "mug-2"] {
            assert!(validate_id(id).is_ok());
        }
        for id in ["", "Mug", "p/q", "3rd", "mug--unit", "mug-", "déjà"] {
            assert!(validate_id(id).is_err(), "{id}");
        }
    }
}
