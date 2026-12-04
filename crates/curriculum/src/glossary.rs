//! Illustrated vocabulary tied to the source asset in the installed lesson pack.
use super::{Asset, Lesson, Pack};
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::{collections::HashSet, ops::Range};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlossaryTerm {
    pub term: String,
    pub definition: String,
    pub observation: String,
    #[serde(default)]
    pub aliases: Vec<String>,
}

#[derive(Debug)]
pub(crate) struct Glossary {
    // Entries point into the pack, so image paths and credits have one source.
    entries: Vec<(usize, usize, usize)>,
    names: Vec<(String, usize)>,
}

impl Glossary {
    pub(crate) fn build(lessons: &[Lesson]) -> Result<Self> {
        let mut entries = Vec::new();
        for (l, lesson) in lessons.iter().enumerate() {
            for (a, asset) in lesson.assets.iter().enumerate() {
                for (t, term) in asset.glossary.iter().enumerate() {
                    ensure!(
                        !term.definition.trim().is_empty() && !term.observation.trim().is_empty(),
                        "lesson '{}' asset '{}' glossary '{}' needs a definition and an observation",
                        lesson.id,
                        asset.id,
                        term.term
                    );
                    entries.push((l, a, t));
                }
            }
        }
        entries
            .sort_by_cached_key(|&(l, a, t)| lessons[l].assets[a].glossary[t].term.to_lowercase());
        let mut names = Vec::new();
        let mut seen = HashSet::new();
        for (index, &(l, a, t)) in entries.iter().enumerate() {
            let entry = &lessons[l].assets[a].glossary[t];
            for term in std::iter::once(&entry.term).chain(&entry.aliases) {
                ensure!(
                    !term.is_empty() && term.trim() == term,
                    "lesson '{}' has an empty or untrimmed glossary name",
                    lessons[l].id
                );
                let key = term.to_ascii_lowercase();
                ensure!(
                    seen.insert(key.clone()),
                    "ambiguous glossary term or alias '{term}'"
                );
                names.push((key, index));
            }
        }
        Ok(Self { entries, names })
    }
}

impl Pack {
    pub fn glossary(&self) -> impl ExactSizeIterator<Item = (&GlossaryTerm, &Asset)> {
        self.glossary.entries.iter().map(|&(l, a, t)| {
            let asset = &self.lessons[l].assets[a];
            (&asset.glossary[t], asset)
        })
    }

    /// Byte ranges in the original prompt, with the longest whole term winning overlaps.
    pub fn terms_in(&self, prompt: &str) -> Vec<(Range<usize>, usize)> {
        let text = prompt.to_ascii_lowercase();
        let mut matches = Vec::new();
        for (name, index) in &self.glossary.names {
            for (start, _) in text.match_indices(name) {
                let end = start + name.len();
                if !text[..start]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_alphanumeric)
                    && !text[end..]
                        .chars()
                        .next()
                        .is_some_and(char::is_alphanumeric)
                {
                    matches.push((start..end, *index));
                }
            }
        }
        matches.sort_by_key(|(range, _)| (range.start, std::cmp::Reverse(range.end)));
        let mut last_end = 0;
        matches.retain(|(range, _)| {
            let keep = range.start >= last_end;
            if keep {
                last_end = range.end;
            }
            keep
        });
        matches
    }
}
