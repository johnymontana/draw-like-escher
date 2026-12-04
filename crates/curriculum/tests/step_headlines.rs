//! Every step of a format 2 lesson in the bundled pack leads with an authored headline: one
//! verb-first line of at most nine words that tells a learner with a pencil in hand what to do
//! now. A step whose prompt states how long it takes also states it in `minutes`, so the studio
//! clock shows it. This check fails the build when a headline is missing, too long or does not
//! lead with the action, or when a timed prompt has no minutes.
use std::collections::HashSet;
use std::path::Path;
use studio_curriculum::{Lesson, Pack};

/// The longest headline, in words.
const MAX_HEADLINE_WORDS: usize = 9;

/// Lessons still written in lesson format 1, with no headlines yet, because an unmerged branch
/// owns their files. They are outside this check while none of their steps has a headline.
/// Author their headlines once those branches merge, then remove them from this list.
/// None remain: marks and mug gained their headlines when issue/demo-marks and issue/demo-mug
/// merged, so every lesson in the pack is checked.
const STILL_FORMAT_1: &[(&str, &str)] = &[];

/// Words a headline cannot open with, because they put something before the action.
const NOT_A_VERB: &[&str] = &[
    "a", "an", "the", "if", "when", "while", "in", "on", "at", "for", "with", "your", "this",
    "that", "it", "my", "panel", "now", "then", "first",
];

/// Counts that make "<count> minutes" a stated time, as in "half a minute" or "two minutes".
const COUNT_WORDS: &[&str] = &[
    "a", "an", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "fifteen", "twenty", "thirty", "forty", "sixty", "ninety",
];

fn outside_the_check() -> String {
    let lessons: Vec<_> = STILL_FORMAT_1
        .iter()
        .map(|(id, branch)| format!("{id} (owned by {branch})"))
        .collect();
    format!(
        "Lessons still in format 1 are outside this check until their branches merge: {}.",
        lessons.join(", ")
    )
}

fn exempt(lesson: &Lesson) -> bool {
    STILL_FORMAT_1.iter().any(|(id, _)| *id == lesson.id)
        && lesson.steps.iter().all(|s| s.headline.is_none())
}

/// Whether `prompt` states how long the step takes: a lead such as "3 minutes · ", as the
/// studio's step line reads it, or a time in minutes or hours anywhere, such as "Spend half a
/// minute in each box". A few seconds inside a sentence ("glance back for one second") time a
/// single action, not the step, and do not count.
fn states_a_time(prompt: &str) -> bool {
    if let Some((lead, _)) = prompt.trim().split_once(" · ")
        && let Some((count, unit)) = lead.split_once(' ')
        && !count.is_empty()
        && count.bytes().all(|b| b.is_ascii_digit())
        && matches!(
            unit,
            "second" | "seconds" | "minute" | "minutes" | "hour" | "hours"
        )
    {
        return true;
    }
    let words: Vec<String> = prompt
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '.')
                .trim_end_matches('.')
                .to_lowercase()
        })
        .collect();
    words.windows(2).any(|pair| {
        let count = &pair[0];
        matches!(pair[1].as_str(), "minute" | "minutes" | "hour" | "hours")
            && (COUNT_WORDS.contains(&count.as_str())
                || (!count.is_empty() && count.chars().all(|c| c.is_ascii_digit() || c == '.')))
    })
}

/// Pencil grades named in `text`, such as "2H", "HB" and "6B".
fn grades_in(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| {
            *w == "HB"
                || (w.len() >= 2
                    && w.len() <= 3
                    && (w.ends_with('H') || w.ends_with('B'))
                    && w[..w.len() - 1].bytes().all(|b| b.is_ascii_digit()))
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_format_2_step_has_a_short_verb_first_headline_and_timed_steps_have_minutes() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pack = Pack::load(manifest.join("../../content/studio")).unwrap();
    assert!(pack.format_version >= 2, "the bundled pack is format 2");
    let note = outside_the_check();
    let mut problems = Vec::new();
    for lesson in pack.lessons.iter().filter(|l| !exempt(l)) {
        let mut seen = HashSet::new();
        for step in &lesson.steps {
            let at = format!("{} step '{}'", lesson.id, step.id);
            let Some(headline) = step.headline.as_deref().map(str::trim) else {
                problems.push(format!("{at} has no headline"));
                continue;
            };
            let words: Vec<_> = headline.split_whitespace().collect();
            if words.len() > MAX_HEADLINE_WORDS {
                problems.push(format!(
                    "{at} headline has {} words, more than {MAX_HEADLINE_WORDS}: {headline}",
                    words.len()
                ));
            }
            let first = words.first().map(|w| {
                w.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase()
            });
            if first
                .as_deref()
                .is_none_or(|w| NOT_A_VERB.contains(&w) || w.chars().any(|c| c.is_ascii_digit()))
            {
                problems.push(format!(
                    "{at} headline does not lead with a verb: {headline}"
                ));
            }
            if headline.ends_with('.') {
                problems.push(format!("{at} headline ends with a full stop: {headline}"));
            }
            for grade in grades_in(headline) {
                if !grades_in(&step.prompt).contains(&grade) {
                    problems.push(format!(
                        "{at} headline names the {grade} pencil, which its prompt does not: {headline}"
                    ));
                }
            }
            if !seen.insert(headline.to_lowercase()) {
                problems.push(format!(
                    "{at} repeats an earlier headline in its lesson: {headline}"
                ));
            }
            if states_a_time(&step.prompt) && step.minutes.is_none() {
                problems.push(format!(
                    "{at} prompt states a time but the step has no minutes: {}",
                    step.prompt
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}\n{note}", problems.join("\n"));
}

#[test]
fn the_headline_check_reads_times_and_grades() {
    assert!(states_a_time("3 minutes · Stand a mug on the table."));
    assert!(states_a_time("30 seconds · Look at the small patch."));
    assert!(states_a_time("Spend half a minute in each box."));
    assert!(states_a_time("Take 2 minutes to block the rim."));
    assert!(!states_a_time("Glance back for one second and point."));
    assert!(!states_a_time(
        "Panel 1 · Route. Open your walking-map project."
    ));
    assert!(!states_a_time(
        "Mark 1.5 cm from the edge and wait briefly."
    ));
    assert_eq!(grades_in("Cross-hatch with 2B and 4B"), ["2B", "4B"]);
    assert_eq!(grades_in("Scale from HB to 6B"), ["HB", "6B"]);
    assert!(grades_in("Label two leaves A and B").is_empty());
}
