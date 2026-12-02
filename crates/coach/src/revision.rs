//! Limit a model's revision suggestion to a region independently supported by both images.
use super::{Feedback, Manifest, Review};
use anyhow::Result;
use image::imageops::FilterType;
use std::path::Path;

const REGIONS: [(&str, &str); 9] = [
    ("TOP_LEFT", "upper left"),
    ("TOP_CENTER", "upper middle"),
    ("TOP_RIGHT", "upper right"),
    ("MIDDLE_LEFT", "middle left"),
    ("CENTER", "center"),
    ("MIDDLE_RIGHT", "middle right"),
    ("BOTTOM_LEFT", "lower left"),
    ("BOTTOM_CENTER", "lower middle"),
    ("BOTTOM_RIGHT", "lower right"),
];

/// Measure coarse changes in ink density on two similarly framed pages. The region
/// is a possible place to look. It cannot identify the subject, judge technique,
/// or distinguish a pencil mark from a change in lighting.
pub(super) struct LocalChange {
    regions: [bool; 9],
}

pub(super) fn locate_change(first: &Path, later: &Path) -> Result<Option<LocalChange>> {
    const SIDE: u32 = 96;
    fn ink(path: &Path) -> Result<Vec<u8>> {
        let mut gray = image::open(path)?
            .resize_exact(SIDE, SIDE, FilterType::Triangle)
            .to_luma8()
            .into_raw();
        let mut ordered = gray.clone();
        ordered.sort_unstable();
        let paper = ordered[ordered.len() * 9 / 10];
        for value in &mut gray {
            *value = paper.saturating_sub(*value);
        }
        Ok(gray)
    }
    let (w1, h1) = image::image_dimensions(first)?;
    let (w2, h2) = image::image_dimensions(later)?;
    let ratio = (w1 as f64 * h2 as f64) / (w2 as f64 * h1 as f64);
    if !(0.97..=1.03).contains(&ratio) {
        return Ok(None);
    }
    let before = ink(first)?;
    let after = ink(later)?;
    let mut shared = 0;
    let mut any = 0;
    let mut changes = [0; 9];
    for (i, (a, b)) in before.into_iter().zip(after).enumerate() {
        shared += usize::from(a > 32 && b > 32);
        any += usize::from(a > 32 || b > 32);
        if a.abs_diff(b) > 32 {
            let x = i % SIDE as usize;
            let y = i / SIDE as usize;
            changes[(y / 32) * 3 + x / 32] += 1;
        }
    }
    // Require substantial overlap in existing marks and a localized difference.
    // Unregistered photos or broad exposure changes commonly fail these checks.
    if any < 16 || shared * 10 < any * 6 {
        return Ok(None);
    }
    let total: usize = changes.iter().sum();
    let (index, peak) = changes.iter().enumerate().max_by_key(|(_, v)| **v).unwrap();
    if *peak < 12 || *peak * 2 <= total {
        return Ok(None);
    }
    // A changed outline can cross the grid line between two cells. Corroborate
    // its neighbor only when it also contains a substantial share of the change.
    let mut regions = [false; 9];
    regions[index] = true;
    for (i, count) in changes.iter().enumerate() {
        let adjacent = (i / 3).abs_diff(index / 3) + (i % 3).abs_diff(index % 3) == 1;
        if adjacent && *count >= 12 && *count * 5 >= total {
            regions[i] = true;
        }
    }
    Ok(Some(LocalChange { regions }))
}

pub(super) fn answer(output: &str, change: LocalChange, pack: Manifest) -> Review {
    let token = output.trim().trim_end_matches('.').trim();
    let selected = REGIONS
        .iter()
        .enumerate()
        .find(|(i, (name, _))| *name == token && change.regions[*i]);
    let Some((_, (_, location))) = selected else {
        return Review::AuthoredCheck("The two checks did not agree on a single area. Place the pages alongside one another and use the authored comparison.".into());
    };
    Review::Feedback {
        advice: Feedback {
            observation: format!("The marks or tones in the {location} of these two photos differ."),
            experiment: "Cover the rest of each page. Put one light tick beside a feature you can locate in both, then trace its edge on scrap paper.".into(),
            check: "Compare the two ticks on the original pages. Decide whether you see a change in the drawing there or a difference in framing or light.".into(),
        },
        model: pack.model_version,
        weights_hash: pack.weights.sha256,
        projector_hash: pack.projector.sha256,
    }
}
pub(super) fn prompt(criterion: &str, reflection: &str) -> String {
    format!(
        "The two pictures are earlier and later drawings. Select one location of a clearly visible change in the marks relevant to this criterion: {criterion}. The learner's own observation is: {reflection}. Independently inspect the pictures. Divide each whole image into equal thirds horizontally and vertically. Output exactly one uppercase token: TOP_LEFT, TOP_CENTER, TOP_RIGHT, MIDDLE_LEFT, CENTER, MIDDLE_RIGHT, BOTTOM_LEFT, BOTTOM_CENTER, BOTTOM_RIGHT, or UNCLEAR. Neither picture shows the original subject."
    )
}
