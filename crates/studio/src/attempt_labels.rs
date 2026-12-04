//! Learner-facing titles for saved drawings, such as
//! "The shape inside a handle, 2nd attempt · p. 4 · Tuesday".
//! Everything is derived from the stored attempts, so no title is ever stored.

use chrono::{DateTime, Datelike, TimeZone};
use studio_library::Attempt;

/// The attempt's place among every drawing of the same lesson, counted from 1
/// in capture order. A draft not yet in `saved` counts after the drawings before it.
pub(super) fn attempt_number<'a>(
    saved: impl IntoIterator<Item = &'a Attempt>,
    a: &Attempt,
) -> usize {
    saved
        .into_iter()
        .filter(|b| {
            b.lesson_id == a.lesson_id
                && b.id != a.id
                && (b.captured_at_ms, b.id) < (a.captured_at_ms, a.id)
        })
        .count()
        + 1
}

/// "Mug" from "mug", for a drawing whose lesson is no longer installed.
pub(super) fn subject_from_id(lesson_id: &str) -> String {
    let words = lesson_id.replace('-', " ");
    let mut chars = words.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// A caption the learner wrote, or none when it only repeats the lesson title
/// or is an older automatic "lesson title · step" caption.
pub(super) fn own_caption<'a>(a: &'a Attempt, lesson_title: Option<&str>) -> Option<&'a str> {
    let caption = a.caption.trim();
    let automatic = |title: &str| {
        caption == title
            || caption == format!("{title} · {}", a.exercise_id)
            || caption == format!("{title} · independent drawing")
    };
    let legacy_suffix = caption.ends_with(&format!(" · {}", a.exercise_id))
        || caption.ends_with(" · independent drawing");
    let repeated = match lesson_title {
        Some(title) => automatic(title),
        None => legacy_suffix,
    };
    (!caption.is_empty() && !repeated).then_some(caption)
}

/// The title of one drawing, with the day told relative to `now_ms`.
pub(super) fn title(
    subject: &str,
    number: usize,
    page: Option<&str>,
    captured_at_ms: i64,
    now_ms: i64,
) -> String {
    title_in(
        subject,
        number,
        page,
        captured_at_ms,
        now_ms,
        &chrono::Local,
    )
}

/// The title of one drawing with its calendar date, for paper that outlives "today".
pub(super) fn dated_title(
    subject: &str,
    number: usize,
    page: Option<&str>,
    captured_at_ms: i64,
) -> String {
    format!("{subject}, {}", dated_details(number, page, captured_at_ms))
}

pub(super) fn dated_details(number: usize, page: Option<&str>, captured_at_ms: i64) -> String {
    let mut parts = vec![format!("{} attempt", ordinal(number))];
    if let Some(reference) = page.and_then(page_label) {
        parts.push(reference);
    }
    if let Some(date) = DateTime::from_timestamp_millis(captured_at_ms) {
        parts.push(
            date.with_timezone(&chrono::Local)
                .format("%-d %B %Y")
                .to_string(),
        );
    }
    parts.join(" · ")
}

fn title_in<Tz: TimeZone>(
    subject: &str,
    number: usize,
    page: Option<&str>,
    captured_at_ms: i64,
    now_ms: i64,
    zone: &Tz,
) -> String {
    let mut title = format!("{subject}, {} attempt", ordinal(number));
    if let Some(page) = page.and_then(page_label) {
        title.push_str(" · ");
        title.push_str(&page);
    }
    if let Some(day) = day_label(captured_at_ms, now_ms, zone) {
        title.push_str(" · ");
        title.push_str(&day);
    }
    title
}

fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// A bare number reads as a page; any other reference is the learner's own words.
fn page_label(page: &str) -> Option<String> {
    let page = page.trim();
    if page.is_empty() {
        None
    } else if page.bytes().all(|b| b.is_ascii_digit()) {
        Some(format!("p. {page}"))
    } else {
        Some(page.to_owned())
    }
}

/// "today", "yesterday", a weekday within the last week, then a calendar date,
/// so two drawings from different days never share a day label.
fn day_label<Tz: TimeZone>(captured_at_ms: i64, now_ms: i64, zone: &Tz) -> Option<String> {
    let local = |ms| DateTime::from_timestamp_millis(ms).map(|t| t.with_timezone(zone));
    let captured = local(captured_at_ms)?.date_naive();
    let days = local(now_ms)
        .map(|now| (now.date_naive() - captured).num_days())
        .unwrap_or(i64::MAX);
    let now_year = local(now_ms).map(|now| now.year());
    Some(match days {
        0 => "today".into(),
        1 => "yesterday".into(),
        2..=6 => captured.format("%A").to_string(),
        _ if now_year == Some(captured.year()) => captured.format("%-d %b").to_string(),
        _ => captured.format("%-d %b %Y").to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use studio_library::{Judgment, JudgmentSource, Outcome, PracticeMode, Uuid};

    const DAY: i64 = 86_400_000;
    // Thursday 3 December 2026, 15:00 UTC.
    const NOW: i64 = 1_796_310_000_000;

    fn drawing(lesson: &str, at: i64) -> Attempt {
        Attempt {
            practice_only: None,
            id: Uuid::new_v4(),
            captured_at_ms: at,
            lesson_id: lesson.into(),
            version: 1,
            exercise_id: "first-draft".into(),
            criterion_id: "opening".into(),
            criterion_prompt: "Which edge changed?".into(),
            skill_id: "negative-space".into(),
            mode: PracticeMode::Guided,
            caption: "The shape inside a handle".into(),
            paper_page: None,
            project_id: None,
            media: None,
            judgment: Judgment {
                source: JudgmentSource::SelfReview,
                outcome: Outcome::Unreviewed,
                observation: String::new(),
            },
        }
    }

    #[test]
    fn two_saves_of_one_lesson_on_different_days_read_as_different_attempts() {
        let mut first = drawing("mug", NOW - 2 * DAY);
        first.paper_page = Some("4".into());
        let mut second = drawing("mug", NOW);
        second.paper_page = Some("5".into());
        let other = drawing("marks", NOW - DAY);
        // The library lists the newest first.
        let saved = [second.clone(), other, first.clone()];
        let label = |a: &Attempt| {
            title_in(
                "The shape inside a handle",
                attempt_number(&saved, a),
                a.paper_page.as_deref(),
                a.captured_at_ms,
                NOW,
                &Utc,
            )
        };
        assert_eq!(
            label(&first),
            "The shape inside a handle, 1st attempt · p. 4 · Tuesday"
        );
        assert_eq!(
            label(&second),
            "The shape inside a handle, 2nd attempt · p. 5 · today"
        );
        // A draft not yet saved is the next attempt.
        assert_eq!(attempt_number(&saved, &drawing("mug", NOW + 1)), 3);
        assert_eq!(attempt_number(&saved, &drawing("marks", NOW + 1)), 2);
    }

    #[test]
    fn equal_capture_times_still_number_distinctly() {
        let (a, b) = (drawing("mug", NOW), drawing("mug", NOW));
        let saved = [a.clone(), b.clone()];
        let mut numbers = [attempt_number(&saved, &a), attempt_number(&saved, &b)];
        numbers.sort();
        assert_eq!(numbers, [1, 2]);
    }

    #[test]
    fn days_are_relative_then_dated() {
        let day = |ago: i64| day_label(NOW - ago * DAY, NOW, &Utc).unwrap();
        assert_eq!(day(0), "today");
        assert_eq!(day(1), "yesterday");
        assert_eq!(day(2), "Tuesday");
        assert_eq!(day(6), "Friday");
        assert_eq!(day(7), "26 Nov");
        assert_eq!(day(14), "19 Nov");
        assert_eq!(day(365), "3 Dec 2025");
        // Local midnight decides the day, not 24 hours.
        let late = NOW + 8 * 3_600_000; // 23:00 the same day
        assert_eq!(
            day_label(NOW - 15 * 3_600_000, late, &Utc).unwrap(),
            "today"
        );
        assert_eq!(
            day_label(NOW - 15 * 3_600_000 - 1, NOW, &Utc).unwrap(),
            "yesterday"
        );
    }

    #[test]
    fn only_a_caption_the_learner_wrote_is_shown_beside_the_title() {
        let title = Some("The shape inside a handle");
        let mut a = drawing("mug", NOW);
        for automatic in [
            "The shape inside a handle",
            "The shape inside a handle · first-draft",
            "",
        ] {
            a.caption = automatic.into();
            assert_eq!(own_caption(&a, title), None, "{automatic}");
        }
        a.caption = "Old lesson · first-draft".into();
        assert_eq!(own_caption(&a, None), None);
        a.caption = " Angular handle ".into();
        assert_eq!(own_caption(&a, title), Some("Angular handle"));
        assert_eq!(own_caption(&a, None), Some("Angular handle"));
    }

    #[test]
    fn pages_ordinals_and_subjects_read_plainly() {
        assert_eq!(page_label("4").as_deref(), Some("p. 4"));
        assert_eq!(page_label(" B / 14 ").as_deref(), Some("B / 14"));
        assert_eq!(page_label("p. 09").as_deref(), Some("p. 09"));
        assert_eq!(page_label("  "), None);
        let ordinals: Vec<_> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 101, 111]
            .map(ordinal)
            .into();
        assert_eq!(
            ordinals,
            [
                "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "23rd",
                "101st", "111th"
            ]
        );
        assert_eq!(subject_from_id("mug"), "Mug");
        assert_eq!(subject_from_id("maps-legend"), "Maps legend");
        assert_eq!(
            title_in("Mug", 1, None, NOW, NOW, &Utc),
            "Mug, 1st attempt · today"
        );
    }
}
