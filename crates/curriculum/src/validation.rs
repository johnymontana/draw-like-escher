use crate::Lesson;
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

pub(crate) fn local_file(root: &Path, relative: &str, field: &str) -> Result<PathBuf> {
    ensure!(
        !relative.contains(['\\', ':'])
            && relative.split('/').all(|s| !matches!(s, "" | "." | "..")),
        "{field}: expected a local relative file path, got '{relative}'"
    );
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
            asset.file = local_file(root, &asset.path, &format!("asset '{}'", asset.id))?;
        }
        let mut criteria = HashSet::new();
        for criterion in &self.criteria {
            insert_id(&mut criteria, &criterion.id, "criteria")?;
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
        }
        insert_id(&mut exercises, &self.transfer.id, "transfer")?;
        ensure!(
            !self.transfer.prompt.trim().is_empty(),
            "transfer prompt is empty"
        );
        referenced(&criteria, &self.transfer.criterion, "transfer criterion")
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
