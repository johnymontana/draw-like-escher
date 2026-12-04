//! Offline, versioned lessons for the paper drawing studio.
mod resources;
mod validation;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

pub use resources::studio_resources;
use validation::{local_file, validate_graph};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    format_version: u32,
    skills: Vec<Skill>,
    lessons: Vec<String>,
}

#[derive(Debug)]
pub struct Pack {
    pub skills: Vec<Skill>,
    pub lessons: Vec<Lesson>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub id: String,
    pub version: u32,
    pub title: String,
    pub skills: Vec<String>,
    pub prerequisites: Vec<String>,
    pub assets: Vec<Asset>,
    pub criteria: Vec<Criterion>,
    pub steps: Vec<Step>,
    pub transfer: Transfer,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub id: String,
    pub path: String,
    pub creator: String,
    pub source: String,
    pub rights: String,
    pub attribution: String,
    pub description: String,
    /// Absolute path resolved and checked at load time.
    #[serde(skip)]
    pub file: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub id: String,
    pub skill: String,
    pub prompt: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub kind: StepKind,
    pub prompt: String,
    pub asset: Option<String>,
    pub criterion: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    Example,
    Practice,
    Error,
    Revision,
    SelfCheck,
    Reflection,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transfer {
    pub id: String,
    pub prompt: String,
    pub criterion: String,
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|err| anyhow::anyhow!("{}: {err}", path.display()))
}

impl Pack {
    /// Load the index, all lessons and their asset paths before exposing the pack.
    pub fn load(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref();
        let root = root
            .canonicalize()
            .with_context(|| format!("open curriculum directory {}", root.display()))?;
        let index_file = local_file(&root, "pack.json", "curriculum index")?;
        let index: Index = read(&index_file)?;
        ensure!(
            index.format_version == 1,
            "{}: unsupported format_version {}",
            index_file.display(),
            index.format_version
        );
        ensure!(
            !index.skills.is_empty() && !index.lessons.is_empty(),
            "{}: skills and lessons must each contain an entry",
            index_file.display()
        );
        let mut skill_ids = HashSet::new();
        for skill in &index.skills {
            validation::insert_id(&mut skill_ids, &skill.id, "skills")
                .with_context(|| index_file.display().to_string())?;
            ensure!(
                !skill.title.trim().is_empty(),
                "{}: skill {} has an empty title",
                index_file.display(),
                skill.id
            );
        }
        let mut lessons = Vec::new();
        let mut locations = Vec::new();
        let mut seen_lessons = HashSet::new();
        for relative in &index.lessons {
            let path = local_file(&root, relative, "pack.json lessons")?;
            let mut lesson: Lesson = read(&path)?;
            if !seen_lessons.insert(lesson.id.clone()) {
                bail!("{}: duplicate lesson ID '{}'", path.display(), lesson.id);
            }
            lesson
                .validate(
                    &skill_ids,
                    path.parent().expect("absolute lesson path has parent"),
                )
                .with_context(|| path.display().to_string())?;
            lessons.push(lesson);
            locations.push(path);
        }
        validate_graph(&lessons, &locations)?;
        Ok(Self {
            skills: index.skills,
            lessons,
        })
    }

    pub fn lesson(&self, id: &str) -> Option<&Lesson> {
        self.lessons.iter().find(|lesson| lesson.id == id)
    }
}

impl Lesson {
    pub fn asset(&self, id: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.id == id)
    }

    pub fn criterion(&self, id: &str) -> Option<&Criterion> {
        self.criteria.iter().find(|criterion| criterion.id == id)
    }

    /// The stage showing exercise `id`: a step's index, or one past the last step
    /// for the independent exercise.
    pub fn stage_of(&self, id: &str) -> Option<usize> {
        if id == self.transfer.id {
            return Some(self.steps.len());
        }
        self.steps.iter().position(|step| step.id == id)
    }

    /// Whether a drawing saved at exercise `exercise_id` and judged by criterion
    /// `criterion_id`, asking `prompt` about `skill`, still belongs to this lesson,
    /// whatever version it was saved under. New pictures and reworded steps keep it.
    /// A removed exercise ID, or a check whose ID, skill or prompt changed, does not.
    pub fn keeps_saved_work(
        &self,
        exercise_id: &str,
        criterion_id: &str,
        skill: &str,
        prompt: &str,
    ) -> bool {
        self.stage_of(exercise_id).is_some()
            && self
                .criterion(criterion_id)
                .is_some_and(|c| c.skill == skill && c.prompt == prompt)
    }
}
