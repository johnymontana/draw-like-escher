use crate::{Demonstration, Lesson, StepKind, Topic};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

pub(crate) fn relative_path(relative: &str, field: &str) -> Result<()> {
    ensure!(
        !relative.contains(['\\', ':'])
            && relative.split('/').all(|s| !matches!(s, "" | "." | "..")),
        "{field}: expected a local relative file path, got '{relative}'"
    );
    Ok(())
}

pub(crate) fn local_file(root: &Path, relative: &str, field: &str) -> Result<PathBuf> {
    relative_path(relative, field)?;
    let candidate = root.join(relative);
    let file = candidate
        .canonicalize()
        .with_context(|| format!("{field}: open {}", candidate.display()))?;
    ensure!(
        file.starts_with(root) && file.is_file(),
        "{field}: {} must be a file inside {}",
        file.display(),
        root.display()
    );
    Ok(file)
}

fn valid_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_lowercase())
        && id.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

pub(crate) fn insert_id<'a>(seen: &mut HashSet<&'a str>, id: &'a str, context: &str) -> Result<()> {
    ensure!(valid_id(id), "{context}: invalid ID '{id}'");
    ensure!(seen.insert(id), "{context}: duplicate ID '{id}'");
    Ok(())
}

fn referenced(ids: &HashSet<&str>, id: &str, field: &str) -> Result<()> {
    ensure!(ids.contains(id), "{field}: unknown reference '{id}'");
    Ok(())
}

/// Lesson and step fields that only format 2 defines.
const FORMAT_2_LESSON_FIELDS: [&str; 2] = ["topic", "demos"];
const FORMAT_2_STEP_FIELDS: [&str; 6] = [
    "demo",
    "demo_still",
    "headline",
    "minutes",
    "repetitions",
    "troubleshooting",
];

/// Refuse, in a format 1 lesson, anything that format 2 added.
pub(crate) fn refuse_format_2(lesson: &serde_json::Value) -> Result<()> {
    let needs = |what: String| -> Result<()> {
        bail!("{what} needs format_version 2 in pack.json; this pack is format 1")
    };
    for field in FORMAT_2_LESSON_FIELDS {
        if lesson.get(field).is_some() {
            needs(format!("field `{field}`"))?;
        }
    }
    for (n, asset) in lesson
        .get("assets")
        .and_then(|a| a.as_array())
        .into_iter()
        .flatten()
        .enumerate()
    {
        for field in ["left_hand_description", "master_study", "glossary"] {
            if asset.get(field).is_some() {
                needs(format!("assets[{n}]: field `{field}`"))?;
            }
        }
    }
    if lesson
        .get("transfer")
        .and_then(|t| t.get("supporting_criteria"))
        .is_some()
    {
        needs("transfer.supporting_criteria".to_owned())?;
    }
    if lesson.get("left_hand_text").is_some() {
        needs("left_hand_text".to_string())?;
    }
    if lesson
        .get("criteria")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .any(|c| c.get("label").is_some())
    {
        needs("criterion label".to_string())?;
    }
    let steps = lesson.get("steps").and_then(|s| s.as_array());
    for (n, step) in steps.into_iter().flatten().enumerate() {
        for field in FORMAT_2_STEP_FIELDS {
            if step.get(field).is_some() {
                needs(format!("steps[{n}]: field `{field}`"))?;
            }
        }
        if step.get("kind").and_then(|k| k.as_str()) == Some("drill") {
            needs(format!("steps[{n}]: step kind `drill`"))?;
        }
    }
    Ok(())
}

/// The pack's topics: refused in format 1, required and checked in format 2.
pub(crate) fn topics(format_version: u32, topics: Option<Vec<Topic>>) -> Result<Vec<Topic>> {
    let topics = match (format_version, topics) {
        (1, None) => return Ok(Vec::new()),
        (1, Some(_)) => {
            bail!("field `topics` needs format_version 2 in pack.json; this pack is format 1")
        }
        (_, None) => bail!(
            "format 2 needs `topics`: the headings lessons are grouped under, in taught order"
        ),
        (_, Some(topics)) => topics,
    };
    ensure!(!topics.is_empty(), "topics must contain an entry");
    let mut ids = HashSet::new();
    for topic in &topics {
        insert_id(&mut ids, &topic.id, "topics")?;
        ensure!(
            !topic.title.trim().is_empty(),
            "topic '{}' has an empty title",
            topic.id
        );
    }
    Ok(topics)
}

/// A format 2 lesson names one of the pack's topics.
pub(crate) fn lesson_topic(lesson: &Lesson, topics: &[&str]) -> Result<()> {
    let known = topics.join(", ");
    match &lesson.topic {
        None => bail!(
            "lesson '{}' has no topic; name one of the pack's topics: {known}",
            lesson.id
        ),
        Some(topic) if !topics.contains(&topic.as_str()) => bail!(
            "lesson '{}' topic '{topic}' is not one of the pack's topics: {known}",
            lesson.id
        ),
        Some(_) => Ok(()),
    }
}

/// Largest repetition target and suggested time a step may carry.
const MAX_REPETITIONS: u32 = 500;
const MAX_MINUTES: f32 = 120.;

impl Lesson {
    pub(crate) fn validate(&mut self, pack_skills: &HashSet<&str>, root: &Path) -> Result<()> {
        ensure!(valid_id(&self.id), "invalid lesson ID '{}'", self.id);
        ensure!(self.version > 0, "version must be positive");
        ensure!(!self.title.trim().is_empty(), "title is empty");
        ensure!(
            !self.skills.is_empty() && !self.criteria.is_empty() && !self.steps.is_empty(),
            "skills, criteria and steps must each contain an entry"
        );
        let mut skills = HashSet::new();
        for id in &self.skills {
            insert_id(&mut skills, id, "skills")?;
            referenced(pack_skills, id, "skills")?;
        }
        let mut prerequisites = HashSet::new();
        for id in &self.prerequisites {
            insert_id(&mut prerequisites, id, "prerequisites")?;
        }
        let mut assets = HashSet::new();
        for asset in &mut self.assets {
            insert_id(&mut assets, &asset.id, "assets")?;
            for (field, text) in [
                ("creator", &asset.creator),
                ("source", &asset.source),
                ("rights", &asset.rights),
                ("attribution", &asset.attribution),
                ("description", &asset.description),
            ] {
                ensure!(
                    !text.trim().is_empty(),
                    "asset '{}': {field} is empty",
                    asset.id
                );
            }
            ensure!(
                asset
                    .left_hand_description
                    .as_ref()
                    .is_none_or(|s| !s.trim().is_empty()),
                "asset '{}': empty left-hand description",
                asset.id
            );
            if let Some(study) = &asset.master_study {
                ensure!(
                    !study.title.trim().is_empty() && !study.prompt.trim().is_empty(),
                    "asset '{}' needs a master-study title and copying prompt",
                    asset.id
                );
            }
            asset.file = local_file(root, &asset.path, &format!("asset '{}'", asset.id))?;
        }
        let mut demos = HashSet::new();
        let mut demo_stills = HashMap::new();
        for demo in &mut self.demos {
            insert_id(&mut demos, &demo.id, "demos")?;
            for (field, text) in [
                ("creator", &demo.creator),
                ("source", &demo.source),
                ("rights", &demo.rights),
                ("attribution", &demo.attribution),
                ("description", &demo.description),
            ] {
                ensure!(
                    !text.trim().is_empty(),
                    "demo '{}': {field} is empty",
                    demo.id
                );
            }
            let context = format!("demo '{}'", demo.id);
            demo.file = local_file(root, &demo.path, &context)?;
            demo.demonstration = Demonstration::load(&demo.file).context(context)?;
            demo_stills.insert(demo.id.clone(), demo.demonstration.still_count());
        }
        let mut criteria = HashSet::new();
        for criterion in &self.criteria {
            insert_id(&mut criteria, &criterion.id, "criteria")?;
            ensure!(
                criterion
                    .label
                    .as_ref()
                    .is_none_or(|label| !label.trim().is_empty()),
                "criterion '{}' has an empty label",
                criterion.id
            );
            referenced(
                &skills,
                &criterion.skill,
                &format!("criterion '{}' skill", criterion.id),
            )?;
            ensure!(
                !criterion.prompt.trim().is_empty(),
                "criterion '{}' prompt is empty",
                criterion.id
            );
        }
        let mut exercises = HashSet::new();
        for step in &self.steps {
            if let Some(guide) = &step.troubleshooting {
                ensure!(
                    [&guide.symptom, &guide.cause, &guide.drill]
                        .into_iter()
                        .chain(&guide.phrases)
                        .all(|text| !text.trim().is_empty()),
                    "step '{}': troubleshooting needs a symptom, possible cause and drill",
                    step.id
                );
            }
            insert_id(&mut exercises, &step.id, "steps")?;
            ensure!(
                !step.prompt.trim().is_empty(),
                "step '{}' prompt is empty",
                step.id
            );
            if let Some(id) = &step.asset {
                referenced(&assets, id, &format!("step '{}' asset", step.id))?;
            }
            if let Some(id) = &step.criterion {
                referenced(&criteria, id, &format!("step '{}' criterion", step.id))?;
            }
            if let Some(id) = &step.demo {
                referenced(&demos, id, &format!("step '{}' demo", step.id))?;
            }
            if let Some(still) = step.demo_still {
                let Some((id, stills)) = step
                    .demo
                    .as_deref()
                    .and_then(|id| demo_stills.get(id).map(|n| (id, *n)))
                else {
                    bail!(
                        "step '{}' demo_still needs a demo on the same step",
                        step.id
                    );
                };
                ensure!(
                    (1..=stills).contains(&still),
                    "step '{}' demo_still {still} must be from 1 to {stills}, the stills of demo '{id}'",
                    step.id
                );
            }
            if let Some(headline) = &step.headline {
                ensure!(
                    !headline.trim().is_empty() && !headline.contains('\n'),
                    "step '{}' headline must be one line of text",
                    step.id
                );
            }
            if let Some(minutes) = step.minutes {
                ensure!(
                    minutes.is_finite() && minutes > 0. && minutes <= MAX_MINUTES,
                    "step '{}' minutes {minutes} must be above 0 and at most {MAX_MINUTES}",
                    step.id
                );
            }
            match (step.kind == StepKind::Drill, step.repetitions) {
                (true, None) => bail!(
                    "step '{}' is a drill and needs a repetitions target",
                    step.id
                ),
                (true, Some(n)) => ensure!(
                    (1..=MAX_REPETITIONS).contains(&n),
                    "step '{}' repetitions {n} must be from 1 to {MAX_REPETITIONS}",
                    step.id
                ),
                (false, Some(_)) => bail!(
                    "step '{}' has repetitions but is not a drill; only drill steps count repetitions",
                    step.id
                ),
                (false, None) => {}
            }
        }
        // An edit to the original instruction must also update its directional counterpart.
        if !self.left_hand_text.is_empty() {
            let mut originals: HashSet<&str> = self
                .steps
                .iter()
                .flat_map(|s| {
                    [Some(s.prompt.as_str()), s.headline.as_deref()]
                        .into_iter()
                        .flatten()
                })
                .collect();
            originals.insert(&self.transfer.prompt);
            for demo in &self.demos {
                let file = &demo.demonstration;
                originals.insert(&demo.description);
                originals.extend(file.stills.iter().map(|s| s.text.as_str()));
                originals.extend(file.captions.iter().map(|s| s.text.as_str()));
                originals.extend(file.photographs.iter().map(|s| s.text.as_str()));
                originals.extend(file.strokes.iter().filter_map(|s| s.caption.as_deref()));
            }
            for (original, alternate) in &self.left_hand_text {
                ensure!(
                    originals.contains(original.as_str()) && !alternate.trim().is_empty(),
                    "invalid left-hand text for '{original}'"
                );
            }
        }
        insert_id(&mut exercises, &self.transfer.id, "transfer")?;
        ensure!(
            !self.transfer.prompt.trim().is_empty(),
            "transfer prompt is empty"
        );
        referenced(&criteria, &self.transfer.criterion, "transfer criterion")?;
        if let Some(supporting) = &self.transfer.supporting_criteria {
            let mut used = HashSet::from([self.transfer.criterion.as_str()]);
            for id in supporting {
                referenced(&criteria, id, "supporting criterion")?;
                insert_id(&mut used, id, "supporting criterion")?;
            }
        }
        Ok(())
    }
}

pub(crate) fn validate_graph(lessons: &[Lesson], locations: &[PathBuf]) -> Result<()> {
    let positions: HashMap<&str, usize> = lessons
        .iter()
        .enumerate()
        .map(|(i, l)| (l.id.as_str(), i))
        .collect();
    let mut edges = Vec::new();
    for (i, lesson) in lessons.iter().enumerate() {
        let mut targets = Vec::new();
        for id in &lesson.prerequisites {
            let index = positions.get(id.as_str()).with_context(|| {
                format!("{}: unknown prerequisite '{id}'", locations[i].display())
            })?;
            targets.push(*index);
        }
        edges.push(targets);
    }
    // Keep the current path on the heap so long prerequisite chains can be checked.
    let mut visited = vec![false; lessons.len()];
    let mut active = vec![false; lessons.len()];
    for start in 0..lessons.len() {
        if visited[start] {
            continue;
        }
        let mut path = vec![(start, 0)];
        active[start] = true;
        while let Some((node, next)) = path.last_mut() {
            if let Some(&target) = edges[*node].get(*next) {
                *next += 1;
                if active[target] {
                    bail!(
                        "{}: prerequisite cycle through '{}' and '{}'",
                        locations[*node].display(),
                        lessons[*node].id,
                        lessons[target].id
                    );
                }
                if !visited[target] {
                    active[target] = true;
                    path.push((target, 0));
                }
            } else {
                visited[*node] = true;
                active[*node] = false;
                path.pop();
            }
        }
    }
    Ok(())
}
