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
    NotObserved,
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
    /// Captured with the drawing. Earlier records use their curriculum exercise as a fallback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice_only: Option<bool>,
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
    /// Older Atlas captures omitted their project. Keep the original payload for safe retries.
    pub fn project_context(&self) -> Option<&str> {
        self.project_id
            .as_deref()
            .or_else(|| (self.lesson_id == "atlas-block").then_some("atlas-block"))
    }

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
    /// The page corners the learner accepted or marked for the photo, straightened after
    /// the drawing is saved. Absent when the photo is kept as taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_corners: Option<crate::PageCorners>,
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

/// The page after `previous`: its last number plus one, keeping the rest of the
/// reference, so "B / 14" gives "B / 15" and "p. 09" gives "p. 10". A sketchbook
/// with no numbered page yet starts at "1".
pub fn next_page(previous: Option<&str>) -> String {
    let previous = previous.map(str::trim).unwrap_or_default();
    let Some(end) = previous
        .rfind(|ch: char| ch.is_ascii_digit())
        .map(|i| i + 1)
    else {
        return "1".into();
    };
    // UTF-8 continuation bytes are never ASCII digits, so `start` is a char boundary.
    let start = end
        - previous.as_bytes()[..end]
            .iter()
            .rev()
            .take_while(|b| b.is_ascii_digit())
            .count();
    let mut digits = previous.as_bytes()[start..end].to_vec();
    // Add one from the right, carrying; a full carry grows the number by a digit.
    let mut carry = true;
    for digit in digits.iter_mut().rev() {
        if !carry {
            break;
        }
        carry = *digit == b'9';
        *digit = if carry { b'0' } else { *digit + 1 };
    }
    if carry {
        digits.insert(0, b'1');
    }
    let digits = String::from_utf8(digits).expect("ASCII digits");
    format!("{}{digits}{}", &previous[..start], &previous[end..])
}

/// A learner may resume a paper exercise before saving an attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumePoint {
    /// The transfer ID for an open session pin-up. A changed transfer starts a new sequence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinup_for: Option<String>,
    /// Paper repetitions in the current set. Earlier cursors have no tally.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repetitions_done: Option<u32>,
    pub lesson_id: String,
    pub version: u32,
    pub exercise_id: String,
}

impl ResumePoint {
    pub(crate) fn validate(&self) -> Result<()> {
        validate_id(&self.lesson_id)?;
        validate_id(&self.exercise_id)?;
        if let Some(transfer) = &self.pinup_for {
            validate_id(transfer)?;
        }
        ensure!(self.version > 0, "Lesson version must be positive");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{next_page, validate_id};

    #[test]
    fn the_next_page_follows_the_last_number_of_the_previous_reference() {
        for (previous, next) in [
            (None, "1"),
            (Some(""), "1"),
            (Some("back cover"), "1"),
            (Some("4"), "5"),
            (Some(" 9 "), "10"),
            (Some("B / 14"), "B / 15"),
            (Some("p. 09"), "p. 10"),
            (Some("Book 2, p. 4"), "Book 2, p. 5"),
            (Some("p. 12 left"), "p. 13 left"),
            (
                Some("p. 99999999999999999999999"),
                "p. 100000000000000000000000",
            ),
            (Some("Seite 7 – Übung"), "Seite 8 – Übung"),
            (Some("Ü7"), "Ü8"),
        ] {
            assert_eq!(next_page(previous), next, "{previous:?}");
        }
    }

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
