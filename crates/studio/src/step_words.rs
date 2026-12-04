//! The words a lesson step shows (I-drill-suggestions): the headline that leads it, the text
//! that supports it, its suggested time and a drill's repetition target. The lesson screen, the
//! reading view and the printed exercise card all read a step through [`lesson_step`], so the
//! three say the same thing.
//!
//! A format 2 step may author its `headline` and `minutes`. Authored values win. Without them
//! the studio reads both from the prompt as it always has ([`step_text`]): the first sentence
//! is the headline and a leading duration such as "3 minutes · " is the suggested time. The
//! time is said once: a duration the prompt opens with never stays in the text, so a step with
//! authored minutes that also opens with a duration shows only the authored minutes. A prompt
//! whose first sentence repeats the authored headline does not repeat it under the headline.
use super::{clock::duration_words, step_text};
use crate::printing::escape_html;
use std::time::Duration;
use studio_curriculum::Lesson;

/// What one step of a lesson shows. The independent drawing after the last step has no
/// authored headline, minutes or repetitions; it reads its prompt like a format 1 step.
#[derive(Debug, PartialEq)]
pub(crate) struct StepWords<'a> {
    /// The suggested time in words, such as "3 minutes" or "30 seconds", on a timed step.
    pub duration: Option<String>,
    /// The instruction to act on, which leads the step.
    pub headline: &'a str,
    /// The rest of the prompt, which may be empty.
    pub body: &'a str,
    /// A drill's repetition target as the learner reads it, such as "Repeat 20 times".
    pub repetitions: Option<String>,
}

impl StepWords<'_> {
    /// The suggested time and repetition target, in that order, for the line that names the
    /// step's phase and position.
    pub fn line_parts(&self) -> impl Iterator<Item = &str> {
        self.duration
            .as_deref()
            .into_iter()
            .chain(self.repetitions.as_deref())
    }
}

/// The words of step `stage` of `lesson`, or of its independent drawing after the last step.
pub(crate) fn lesson_step(lesson: &Lesson, stage: usize) -> StepWords<'_> {
    lesson_step_for(lesson, stage, false)
}

pub(crate) fn lesson_step_for(lesson: &Lesson, stage: usize, left: bool) -> StepWords<'_> {
    let step = lesson.steps.get(stage);
    let prompt = step.map_or(lesson.transfer.prompt.as_str(), |s| s.prompt.as_str());
    let prompt = lesson.oriented_text(prompt, left);
    let derived = step_text(prompt);
    let authored_minutes = step
        .and_then(|s| s.minutes)
        .filter(|m| m.is_finite() && *m > 0.)
        .map(|m| duration_words(Duration::from_secs_f32(m * 60.)));
    let authored_headline = step
        .and_then(|s| s.headline.as_deref())
        .map(|s| lesson.oriented_text(s, left))
        .map(str::trim)
        .filter(|h| !h.is_empty());
    let (headline, body) = match authored_headline {
        Some(headline) if same_sentence(headline, derived.headline) => (headline, derived.body),
        Some(headline) => (headline, without_duration(prompt, derived.duration)),
        None => (derived.headline, derived.body),
    };
    StepWords {
        duration: authored_minutes.or_else(|| derived.duration.map(str::to_owned)),
        headline,
        body,
        repetitions: step.and_then(|s| s.repetitions).map(repetition_words),
    }
}

/// The step's words for the reading view and the printed card: the headline in bold, the text
/// that supports it, and a drill's repetition target. The suggested time is left to the clock
/// paragraph those pages print beside it ([`super::clock_keys_html`]), so it is said once.
pub(crate) fn html(words: &StepWords) -> String {
    let mut html = format!("<p><strong>{}</strong></p>", escape_html(words.headline));
    if !words.body.is_empty() {
        html.push_str(&format!("<p>{}</p>", escape_html(words.body)));
    }
    if let Some(repetitions) = &words.repetitions {
        html.push_str(&format!("<p>{}.</p>", escape_html(repetitions)));
    }
    html
}

/// `prompt` without the leading duration `step_text` found in it.
fn without_duration<'a>(prompt: &'a str, duration: Option<&str>) -> &'a str {
    let prompt = prompt.trim();
    match (duration, prompt.split_once(" · ")) {
        (Some(duration), Some((lead, rest))) if lead == duration => rest.trim(),
        _ => prompt,
    }
}

/// Whether a headline and a prompt's first sentence say the same thing, ignoring a closing
/// full stop and the case of ASCII letters.
fn same_sentence(a: &str, b: &str) -> bool {
    let trim = |s: &str| s.trim().trim_end_matches('.').trim_end().to_owned();
    trim(a).eq_ignore_ascii_case(&trim(b))
}

/// A drill's repetition target as the learner reads it.
fn repetition_words(count: u32) -> String {
    match count {
        1 => "Do it once".into(),
        n => format!("Repeat {n} times"),
    }
}

#[cfg(test)]
mod tests {
    use super::{StepWords, lesson_step};
    use studio_curriculum::Pack;

    fn pack(dir: &str) -> Pack {
        Pack::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir)).unwrap()
    }

    /// The format 2 fixture authors headlines, minutes and a drill: the step shows them, and
    /// the prompt follows the headline whole because its first sentence is something else.
    #[test]
    fn authored_headline_minutes_and_repetitions_lead_a_drill() {
        let pack = pack("../../content/schema/fixtures/format-2");
        let lesson = pack.lesson("strip").unwrap();
        let drill = lesson.steps.iter().position(|s| s.id == "tapers").unwrap();
        assert_eq!(
            lesson_step(lesson, drill),
            StepWords {
                duration: Some("2 minutes".into()),
                headline: "Pull thirty light lines",
                body: "Fill a margin with short, light lines that start firm and lift off. Count them as you go.",
                repetitions: Some("Repeat 30 times".into()),
            }
        );
        let words = lesson_step(lesson, drill);
        assert_eq!(
            words.line_parts().collect::<Vec<_>>(),
            ["2 minutes", "Repeat 30 times"]
        );
        // Half a minute reads as thirty seconds, as on the clock.
        let reverse = lesson.steps.iter().position(|s| s.id == "reverse").unwrap();
        let words = lesson_step(lesson, reverse);
        assert_eq!(words.duration.as_deref(), Some("30 seconds"));
        // No authored headline: the first sentence leads, as in format 1.
        assert_eq!(
            words.headline,
            "In a second thumbnail, darken the distant fold"
        );
        assert_eq!(words.body, "Point to the edge that now looks closer.");
        // No minutes and no duration in the prompt: untimed.
        let repair = lesson.steps.iter().position(|s| s.id == "repair").unwrap();
        assert_eq!(lesson_step(lesson, repair).duration, None);
        assert_eq!(lesson_step(lesson, repair).repetitions, None);
    }

    /// The shipped ellipses lesson opens each prompt with its headline: it is shown once.
    #[test]
    fn a_prompt_that_repeats_its_headline_does_not_say_it_twice() {
        let pack = pack("../../content/studio");
        let lesson = pack.lesson("ellipses").unwrap();
        let drill = lesson.steps.iter().position(|s| s.id == "twenty").unwrap();
        let words = lesson_step(lesson, drill);
        assert_eq!(words.headline, "Fill a page with twenty ellipses");
        assert!(
            words
                .body
                .starts_with("Make each about as long as a finger")
        );
        assert_eq!(words.duration.as_deref(), Some("5 minutes"));
        assert_eq!(words.repetitions.as_deref(), Some("Repeat 20 times"));
        // The edges lesson's headlines are not in its prompts: the whole prompt follows.
        let edges = pack.lesson("edges").unwrap();
        let first = lesson_step(edges, 0);
        assert_eq!(first.headline, "Draw the egg before any example");
        assert_eq!(first.body, edges.steps[0].prompt);
        assert_eq!(first.duration.as_deref(), Some("5 minutes"));
    }

    /// Authored minutes replace a duration the prompt opens with; the time is said once.
    #[test]
    fn authored_minutes_replace_a_duration_in_the_prompt() {
        let pack = pack("../../content/schema/fixtures/format-2");
        let mut lesson = pack.lessons.into_iter().next().unwrap();
        let step = &mut lesson.steps[2];
        step.prompt = "3 minutes · Draw the outline lightly. Trace the near edge again.".into();
        step.minutes = Some(4.);
        step.headline = None;
        let words = lesson_step(&lesson, 2);
        assert_eq!(words.duration.as_deref(), Some("4 minutes"));
        assert_eq!(words.headline, "Draw the outline lightly");
        assert_eq!(words.body, "Trace the near edge again.");
        // With an authored headline the prompt follows it without its duration.
        lesson.steps[2].headline = Some("Pass over the near edge".into());
        let words = lesson_step(&lesson, 2);
        assert_eq!(words.headline, "Pass over the near edge");
        assert_eq!(
            words.body,
            "Draw the outline lightly. Trace the near edge again."
        );
        assert!(!words.body.contains("minutes"));
        // Without authored minutes the prompt's duration is the step's time, as before.
        lesson.steps[2].minutes = None;
        assert_eq!(
            lesson_step(&lesson, 2).duration.as_deref(),
            Some("3 minutes")
        );
    }

    /// A format 1 lesson reads exactly as before, step by step.
    #[test]
    fn a_format_1_step_reads_from_its_prompt() {
        let pack = pack("../../content/schema/fixtures/valid");
        let lesson = &pack.lessons[0];
        for stage in 0..=lesson.steps.len() {
            let words = lesson_step(lesson, stage);
            let prompt = lesson
                .steps
                .get(stage)
                .map_or(&lesson.transfer.prompt, |s| &s.prompt);
            let derived = super::step_text(prompt);
            assert_eq!(
                (words.headline, words.body, words.duration.as_deref()),
                (derived.headline, derived.body, derived.duration)
            );
            assert_eq!(words.repetitions, None);
        }
    }
}
