// Validate optional browser records before the exchange restorer opens its staging library.
use super::{Judgment, Outcome, Uuid, model::validate_id};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn array(value: &Value) -> Result<&[Value]> {
    Ok(value
        .as_array()
        .context("Expected an array in sketchbook")?)
}
fn text<'a>(value: &'a Value, label: &str) -> Result<&'a str> {
    value
        .as_str()
        .filter(|v| !v.trim().is_empty())
        .with_context(|| format!("Invalid {label} in sketchbook"))
}
fn uuid(value: &Value) -> Result<Uuid> {
    let id = Uuid::parse_str(text(value, "record ID")?)?;
    ensure!(!id.is_nil(), "Empty record ID");
    Ok(id)
}
fn points(value: &Value) -> Result<[f64; 2]> {
    let [x, y] = array(value)? else {
        anyhow::bail!("Invalid coordinates")
    };
    Ok([
        x.as_f64().context("Invalid x")?,
        y.as_f64().context("Invalid y")?,
    ])
}
fn date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return false;
    }
    let year: u32 = value[..4].parse().expect("digits checked");
    let month: u32 = value[5..7].parse().expect("digits checked");
    let day: u32 = value[8..].parse().expect("digits checked");
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let end = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    day >= 1 && day <= end
}
fn answer(value: &Value) -> Result<()> {
    let j: Judgment = serde_json::from_value(value.clone())?;
    ensure!(
        j.outcome != Outcome::Observed || !j.observation.trim().is_empty(),
        "An observed judgment requires an observation"
    );
    if !value["checked_at_ms"].is_null() {
        ensure!(
            value["checked_at_ms"]
                .as_u64()
                .is_some_and(|n| n <= 9_007_199_254_740_991),
            "Invalid assessment date"
        );
    }
    ensure!(
        value["previous_image"].is_null() || value["previous_image"].is_boolean(),
        "Invalid image provenance"
    );
    Ok(())
}
fn tile(value: &Value) -> Result<()> {
    ensure!(value["rotate"].is_boolean(), "Invalid tile orientation");
    for p in array(&value["points"])? {
        ensure!(
            points(p)?
                .iter()
                .all(|v| v.fract() == 0. && (-2. ..=10.).contains(v)),
            "Invalid tile point"
        );
    }
    Ok(())
}
pub(crate) fn validate(document: &Value) -> Result<()> {
    let mut pages = BTreeMap::new();
    for page in array(&document["pages"])? {
        let id = uuid(&page["id"])?;
        ensure!(pages.insert(id, page).is_none(), "Duplicate drawing");
        if !page["observation_date"].is_null() {
            ensure!(
                date(text(&page["observation_date"], "field date")?),
                "Invalid observation date"
            );
        }
        ensure!(
            page["criterion_label"].is_null() || page["criterion_label"].is_string(),
            "Invalid criterion label"
        );
        answer(&page["judgment"])?;
        if !page["previous_answers"].is_null() {
            for a in array(&page["previous_answers"])? {
                answer(a)?;
            }
        }
        if !page["supporting_checks"].is_null() {
            let mut seen = BTreeSet::from([text(&page["criterion_id"], "criterion")?]);
            for check in array(&page["supporting_checks"])? {
                let id = text(&check["criterion_id"], "supporting criterion")?;
                validate_id(id)?;
                validate_id(text(&check["skill_id"], "supporting skill")?)?;
                ensure!(seen.insert(id), "Duplicate supporting criterion");
                text(&check["criterion_prompt"], "supporting prompt")?;
                text(&check["criterion_label"], "supporting label")?;
                answer(&check["judgment"])?;
            }
        }
    }
    let settings = &document["settings"];
    if let Some(values) = settings.get("comparisons") {
        let mut ids = BTreeSet::new();
        for n in array(values)? {
            let a = uuid(&n["earlier"])?;
            let b = uuid(&n["later"])?;
            let earlier = pages.get(&a).context("Missing earlier drawing")?;
            let later = pages.get(&b).context("Missing later drawing")?;
            ensure!(
                a != b && ids.insert(uuid(&n["id"])?),
                "Invalid comparison identity"
            );
            text(&n["reflection"], "comparison observation")?;
            text(&n["comparison"], "comparison prompt")?;
            ensure!(n["starter"].is_string(), "Invalid comparison starter");
            match n["kind"].as_str() {
                Some("general") => ensure!(
                    n["criterion_key"].is_null(),
                    "General comparison attached to a criterion"
                ),
                Some("criterion") => {
                    let expected = format!(
                        "{}/{}/{}",
                        text(&later["lesson_id"], "lesson")?,
                        later["version"],
                        text(&later["criterion_id"], "criterion")?
                    );
                    ensure!(
                        n["criterion_key"] == expected
                            && earlier["skill_id"] == later["skill_id"]
                            && earlier["practice_only"] != true
                            && later["practice_only"] != true,
                        "Invalid comparison criterion"
                    );
                }
                _ => anyhow::bail!("Unknown comparison kind"),
            }
            if !n["marker"].is_null() {
                let m = &n["marker"];
                ensure!(
                    uuid(&m["page"])? == b
                        && m["image"].is_string()
                        && ["x", "y"]
                            .iter()
                            .all(|k| m[*k].as_f64().is_some_and(|n| (0. ..=1.).contains(&n))),
                    "Invalid comparison marker"
                );
            }
        }
    }
    if let Some(values) = settings.get("readerTrials") {
        let mut trials = BTreeSet::new();
        for trial in array(values)? {
            ensure!(trials.insert(uuid(&trial["id"])?), "Duplicate reader trial");
            let mut cards = BTreeSet::new();
            for id in array(&trial["cards"])? {
                let id = uuid(id)?;
                ensure!(
                    pages.contains_key(&id) && cards.insert(id),
                    "Missing or repeated reader card"
                );
            }
            ensure!(
                (3..=4).contains(&cards.len()),
                "Invalid reader trial length"
            );
            text(&trial["task"], "reader task")?;
            for note in array(&trial["notes"])? {
                text(note, "reader note")?;
            }
        }
    }
    if let Some(studies) = settings.get("tileStudies") {
        ensure!(studies.is_object(), "Invalid tile studies");
        if !studies["draft"].is_null() {
            tile(&studies["draft"])?;
        }
        if !studies["alternatives"].is_null() {
            let mut ids = BTreeSet::new();
            for alt in array(&studies["alternatives"])? {
                tile(alt)?;
                ensure!(ids.insert(uuid(&alt["id"])?), "Duplicate tile study");
            }
        }
    }
    if let Some(values) = settings.get("terrainProfiles") {
        let mut ids = BTreeSet::new();
        for profile in array(values)? {
            points(&profile["start"])?;
            points(&profile["end"])?;
            if let Some(marks) = profile.get("marks") {
                ensure!(
                    ids.insert(uuid(&profile["id"])?) && profile["revealed"].is_boolean(),
                    "Invalid profile identity or reveal"
                );
                for mark in array(marks)? {
                    points(&mark["site"])?;
                    ensure!(
                        mark["t"].as_f64().is_some_and(|t| (0. ..=1.).contains(&t)),
                        "Invalid profile position"
                    );
                    ensure!(
                        match mark["kind"].as_str() {
                            Some("contour") =>
                                matches!(mark["h"].as_i64(), Some(100 | 110 | 120 | 130 | 140)),
                            Some("spot") => mark["h"] == 145,
                            _ => false,
                        },
                        "Invalid survey height"
                    );
                }
            } else {
                ensure!(
                    profile.get("id").is_none() && profile.get("revealed").is_none(),
                    "Missing terrain marks"
                );
            }
        }
    }
    Ok(())
}
