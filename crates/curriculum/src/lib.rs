//! Offline, versioned lessons for the paper drawing studio.
pub mod demo;
mod glossary;
pub use glossary::GlossaryTerm;
mod resources;
mod validation;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

pub use demo::Demonstration;
pub use resources::studio_resources;
use validation::{local_file, validate_graph};

/// Pack format versions this loader reads. Format 2 adds topics, demonstrations, step
/// headlines, suggested minutes and drill steps; format 1 packs load as they always have.
pub const FORMAT_VERSIONS: [u32; 2] = [1, 2];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    format_version: u32,
    /// Format 2, required there.
    topics: Option<Vec<Topic>>,
    skills: Vec<Skill>,
    lessons: Vec<String>,
}

#[derive(Debug)]
pub struct Pack {
    pub format_version: u32,
    /// Format 2: the headings lessons are grouped under, in taught order. Empty in format 1.
    pub topics: Vec<Topic>,
    pub skills: Vec<Skill>,
    pub lessons: Vec<Lesson>,
    glossary: glossary::Glossary,
}

/// Format 2: a larger unit of the curriculum, such as Foundations or Maps.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topic {
    pub id: String,
    pub title: String,
}

/// The lessons of one topic, as positions in [`Pack::lessons`] in the pack's lesson order.
/// A format 1 pack has a single group with no topic.
#[derive(Debug)]
pub struct TopicGroup<'a> {
    pub topic: Option<&'a Topic>,
    pub lessons: Vec<usize>,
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
    /// Alternative words for directions that change when the teaching plate is reflected.
    #[serde(default)]
    pub left_hand_text: std::collections::BTreeMap<String, String>,
    pub id: String,
    pub version: u32,
    pub title: String,
    /// Format 2, required there: the ID of one of the pack's topics.
    pub topic: Option<String>,
    pub skills: Vec<String>,
    pub prerequisites: Vec<String>,
    pub assets: Vec<Asset>,
    /// Format 2: recorded demonstrations that steps of this lesson show. Optional.
    #[serde(default)]
    pub demos: Vec<Demo>,
    pub criteria: Vec<Criterion>,
    pub steps: Vec<Step>,
    pub transfer: Transfer,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    /// Opts a lettering-free reference into reflection with its corresponding description.
    pub left_hand_description: Option<String>,
    pub id: String,
    pub path: String,
    pub creator: String,
    pub source: String,
    pub rights: String,
    pub attribution: String,
    pub description: String,
    /// An optional five-centimetre copying exercise in the technique library (format 2).
    pub master_study: Option<MasterStudy>,
    #[serde(default)]
    pub glossary: Vec<GlossaryTerm>,
    /// Absolute path resolved and checked at load time.
    #[serde(skip)]
    pub file: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasterStudy {
    pub title: String,
    pub prompt: String,
}

/// Format 2: a demonstration file, declared with the same provenance as an asset.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demo {
    /// Present only the captioned storyboard when a distribution has not qualified playback.
    #[serde(default)]
    pub stills_only: bool,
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
    /// The file's strokes and stills, read and checked at load time.
    #[serde(skip)]
    pub demonstration: Demonstration,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub id: String,
    pub label: Option<String>,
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
    /// Format 2: the lesson demonstration this step shows.
    pub demo: Option<String>,
    /// Format 2: the still, counted from 1, at which this step opens its demonstration, so a
    /// step that teaches a later part of a shared demonstration starts there. Default: the
    /// start, with the first still under reduced motion.
    pub demo_still: Option<usize>,
    /// Format 2: a short, verb-first line that leads the step.
    pub headline: Option<String>,
    /// Format 2: suggested time for the step, for the studio clock. 0.5 is thirty seconds.
    pub minutes: Option<f32>,
    /// Format 2: how many marks a drill step asks for. Required on drill steps only.
    pub repetitions: Option<u32>,
    /// The symptom and explanation that link a learner to this exercise from the catalogue.
    pub troubleshooting: Option<Troubleshooting>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Troubleshooting {
    #[serde(default)]
    pub phrases: Vec<String>,
    pub symptom: String,
    pub cause: String,
    pub drill: String,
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
    /// Format 2: repeated marks counted against `repetitions`.
    Drill,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transfer {
    pub id: String,
    pub prompt: String,
    pub criterion: String,
    /// Checks that also apply on the independent sheet. Older packs include all other skills.
    pub supporting_criteria: Option<Vec<String>>,
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|err| anyhow::anyhow!("{}: {err}", path.display()))
}

/// Read a lesson file. A format 1 pack refuses the fields and step kind that format 2 added,
/// exactly as it refused any unknown field before format 2 existed.
fn read_lesson(path: &Path, format_version: u32) -> Result<Lesson> {
    if format_version == 1 {
        let raw: serde_json::Value = read(path)?;
        validation::refuse_format_2(&raw).with_context(|| path.display().to_string())?;
    }
    read(path)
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
            FORMAT_VERSIONS.contains(&index.format_version),
            "{}: unsupported format_version {}; this studio reads format 1 and format 2",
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
        let topics = validation::topics(index.format_version, index.topics)
            .with_context(|| index_file.display().to_string())?;
        let topic_ids: Vec<&str> = topics.iter().map(|t| t.id.as_str()).collect();
        let mut lessons = Vec::new();
        let mut locations = Vec::new();
        let mut seen_lessons = HashSet::new();
        for relative in &index.lessons {
            let path = local_file(&root, relative, "pack.json lessons")?;
            let mut lesson = read_lesson(&path, index.format_version)?;
            if !seen_lessons.insert(lesson.id.clone()) {
                bail!("{}: duplicate lesson ID '{}'", path.display(), lesson.id);
            }
            lesson
                .validate(
                    &skill_ids,
                    path.parent().expect("absolute lesson path has parent"),
                )
                .with_context(|| path.display().to_string())?;
            if index.format_version >= 2 {
                validation::lesson_topic(&lesson, &topic_ids)
                    .with_context(|| path.display().to_string())?;
            }
            lessons.push(lesson);
            locations.push(path);
        }
        validate_graph(&lessons, &locations)?;
        for topic in &topics {
            ensure!(
                lessons
                    .iter()
                    .any(|l| l.topic.as_deref() == Some(&topic.id)),
                "{}: topic '{}' has no lessons; give it a lesson or remove it",
                index_file.display(),
                topic.id
            );
        }
        let glossary = glossary::Glossary::build(&lessons)?;
        Ok(Self {
            glossary,
            format_version: index.format_version,
            topics,
            skills: index.skills,
            lessons,
        })
    }

    pub fn troubleshooting(&self) -> impl Iterator<Item = (usize, usize, &Troubleshooting)> {
        self.lessons.iter().enumerate().flat_map(|(lesson, unit)| {
            unit.steps
                .iter()
                .enumerate()
                .filter_map(move |(stage, step)| {
                    step.troubleshooting
                        .as_ref()
                        .map(|guide| (lesson, stage, guide))
                })
        })
    }

    /// Resolve one unambiguous authored symptom. Whole-word matching keeps unrelated
    /// subjects and partial words from turning into advice.
    pub fn question_hint(&self, question: &str) -> Option<usize> {
        fn words(text: &str) -> Vec<String> {
            text.split(|c: char| !c.is_alphanumeric())
                .filter(|word| !word.is_empty())
                .map(str::to_lowercase)
                .collect()
        }
        let question = words(question);
        let mut matches = self
            .troubleshooting()
            .enumerate()
            .filter(|(_, (_, _, guide))| {
                std::iter::once(&guide.symptom)
                    .chain(&guide.phrases)
                    .any(|text| {
                        let phrase = words(text);
                        !phrase.is_empty()
                            && question.windows(phrase.len()).any(|part| part == phrase)
                    })
            });
        let (index, _) = matches.next()?;
        matches.next().is_none().then_some(index)
    }

    /// The catalogue: every lesson under its topic, topics in the pack's order and lessons
    /// in the pack's lesson order within each. A format 1 pack is one group with no topic.
    pub fn by_topic(&self) -> Vec<TopicGroup<'_>> {
        self.group_by_topic(&(0..self.lessons.len()).collect::<Vec<_>>())
    }

    /// Some of the pack's lessons, given as positions in [`Pack::lessons`], grouped and
    /// ordered as [`Pack::by_topic`] does, leaving out topics that hold none of them.
    pub fn group_by_topic(&self, lessons: &[usize]) -> Vec<TopicGroup<'_>> {
        let among = |filter: &dyn Fn(&Lesson) -> bool| -> Vec<usize> {
            (0..self.lessons.len())
                .filter(|i| lessons.contains(i) && filter(&self.lessons[*i]))
                .collect()
        };
        if self.topics.is_empty() {
            return vec![TopicGroup {
                topic: None,
                lessons: among(&|_| true),
            }];
        }
        self.topics
            .iter()
            .map(|topic| TopicGroup {
                topic: Some(topic),
                lessons: among(&|l| l.topic.as_deref() == Some(&topic.id)),
            })
            .filter(|group| !group.lessons.is_empty())
            .collect()
    }

    /// Every lesson position in catalogue order: [`Pack::by_topic`] read straight through.
    pub fn catalogue_order(&self) -> Vec<usize> {
        self.by_topic()
            .into_iter()
            .flat_map(|group| group.lessons)
            .collect()
    }

    pub fn topic(&self, id: &str) -> Option<&Topic> {
        self.topics.iter().find(|topic| topic.id == id)
    }

    pub fn lesson(&self, id: &str) -> Option<&Lesson> {
        self.lessons.iter().find(|lesson| lesson.id == id)
    }
}

impl Asset {
    pub fn description_for(&self, left: bool) -> &str {
        if left {
            self.left_hand_description
                .as_deref()
                .unwrap_or(&self.description)
        } else {
            &self.description
        }
    }
    pub fn reflects(&self, left: bool) -> bool {
        left && self.left_hand_description.is_some()
    }
}

impl Lesson {
    pub fn oriented_text<'a>(&'a self, words: &'a str, left: bool) -> &'a str {
        if left {
            self.left_hand_text
                .get(words)
                .map(String::as_str)
                .unwrap_or(words)
        } else {
            words
        }
    }
    pub fn asset(&self, id: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.id == id)
    }

    pub fn demo(&self, id: &str) -> Option<&Demo> {
        self.demos.iter().find(|demo| demo.id == id)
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
