//! Independently qualified, local workshop reviews. A model can point to a region or abstain.
//! The text shown for a marked region is grounded in the staged drawing and an authored check.
use super::{Feedback, Manifest, Review};
use anyhow::Result;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workshop {
    Repeat,
    Hierarchy,
    Route,
    Specimen,
}

impl Workshop {
    pub fn for_lesson(id: &str) -> Option<Self> {
        match id {
            "escher-tile" | "escher-edge" => Some(Self::Repeat),
            "ui-hierarchy" => Some(Self::Hierarchy),
            "maps-legend" | "maps-landmarks" => Some(Self::Route),
            "nature-specimens" | "nature-observe" => Some(Self::Specimen),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Repeat => "shared-contour",
            Self::Hierarchy => "first-action",
            Self::Route => "route-legibility",
            Self::Specimen => "field-evidence",
        }
    }

    pub fn paper_test(self) -> &'static str {
        match self {
            Self::Repeat => {
                "Trace four copies of the shared contour. Slide the copies together at a corner. Follow each silhouette through the join with the pencil tip."
            }
            Self::Hierarchy => {
                "Cover the words. Lighten one secondary outline in a tracing and point to the first action at arm’s length. Compare it with your intended action."
            }
            Self::Route => {
                "Lay tracing paper over the fork at pocket size. Follow the route past the nearest label. Mark any place where you accidentally follow a contour instead."
            }
            Self::Specimen => {
                "Choose two equal spans on the subject and your page. Count one visible feature, such as leaf teeth, in each span. Write what you see beside the marks."
            }
        }
    }

    pub fn feature(self) -> &'static str {
        match self {
            Self::Repeat => "a shared contour or repeat seam",
            Self::Hierarchy => "the outlines of the intended first action and a competing control",
            Self::Route => "a fork where a route, a label or a contour can be compared",
            Self::Specimen => "an observed feature a reader can locate on the specimen drawing",
        }
    }

    pub(super) fn prompt(self, intent: &str, reference: bool) -> String {
        let input = if reference {
            "Image one is the chosen reference. Read the last image as the drawing."
        } else {
            "Only the drawing is available. Judge visible marks on that sheet."
        };
        format!(
            "{input} Locate {}. Think of the drawing as a 3 by 3 grid, numbered 1 through 9 in reading order. Return exactly one digit for a cell containing the feature; return STYLE if the stated choice is deliberate and no change is called for, or UNCLEAR when the feature cannot be located. Learner intent: {intent}",
            self.feature()
        )
    }

    pub(super) fn answer(self, reply: &str, drawing: &Path, pack: Manifest) -> Result<Review> {
        let text = reply.trim();
        if text == "STYLE" {
            return Ok(Review::AuthoredCheck(format!(
                "Keep the choice you intended. To check how it reads, try this on a tracing. {}",
                self.paper_test()
            )));
        }
        let unclear = || {
            Review::ClearerView(format!(
                "Choose a closer, evenly lit crop that includes {}.",
                self.feature()
            ))
        };
        let Some(cell) = ["1", "2", "3", "4", "5", "6", "7", "8", "9"]
            .iter()
            .position(|n| *n == text)
        else {
            return Ok(unclear());
        };
        let preview = image::open(drawing)?.thumbnail_exact(90, 90).to_luma8();
        let x = (cell as u32 % 3) * 30;
        let y = (cell as u32 / 3) * 30;
        let mut values: Vec<_> = (y..y + 30)
            .flat_map(|row| (x..x + 30).map(move |col| (col, row)))
            .map(|(x, y)| preview.get_pixel(x, y)[0])
            .collect();
        values.sort_unstable();
        // Several dark pixels must survive scaling. A single speck cannot establish a feature.
        if values[810].saturating_sub(values[8]) < 24 {
            return Ok(unclear());
        }
        let location = [
            "upper left",
            "upper middle",
            "upper right",
            "middle left",
            "centre",
            "middle right",
            "lower left",
            "lower middle",
            "lower right",
        ][cell];
        Ok(Review::Feedback {
            advice: Feedback {
                observation: format!("Dark and light marks are visible in the {location} of this crop. Start there and locate {}.", self.feature()),
                experiment: self.paper_test().into(),
                check: "Compare the tracing with the original. Point to the mark that supports your reading before changing your drawing.".into(),
            },
            model: pack.model_version, weights_hash: pack.weights.sha256, projector_hash: pack.projector.sha256,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cancel, ImageRole, Request, run_review};
    use std::{
        fs,
        time::{Duration, Instant},
    };

    const CASES: [(Workshop, &str, &str, &str, &str); 4] = [
        (
            Workshop::Repeat,
            "escher/tile",
            "nine",
            "flip",
            "I turned one repeat deliberately to break the pattern.",
        ),
        (
            Workshop::Hierarchy,
            "ui/hierarchy",
            "weights",
            "competition",
            "I intend these two choices to share equal weight.",
        ),
        (
            Workshop::Route,
            "maps/legend",
            "pocket-key",
            "collision",
            "I want the hand-lettered place name to dominate this souvenir map.",
        ),
        (
            Workshop::Specimen,
            "nature/specimens",
            "equal-bars",
            "mixed-bars",
            "I enlarged one specimen for a detail drawing and intend to label the magnification.",
        ),
    ];

    #[test]
    fn each_workshop_has_an_independent_gate_and_corroborates_the_selected_cell() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        for (rubric, _, _, _, _) in CASES {
            let tmp = tempfile::tempdir()?;
            let (mut req, runner) = crate::tests::fixture(tmp.path(), "printf 5");
            let evaluate = |req: &Request| {
                run_review(
                    req,
                    &runner,
                    &Cancel::default(),
                    Duration::from_secs(3),
                    Some(rubric),
                )
            };
            assert!(matches!(evaluate(&req)?, Review::AuthoredCheck(_)));
            let mut manifest: serde_json::Value =
                serde_json::from_slice(&fs::read(&req.manifest)?)?;
            manifest["workshop_criteria"] = serde_json::json!([rubric.key()]);
            fs::write(&req.manifest, serde_json::to_vec(&manifest)?)?;
            // JPEG staging, no external reference, with a visible marked centre.
            let jpeg = tmp.path().join("graphite.jpg");
            image::GrayImage::from_fn(90, 90, |x, _| {
                image::Luma([if x % 5 == 0 { 25 } else { 237 }])
            })
            .save(&jpeg)?;
            req.drawing = jpeg.clone();
            req.reference = None;
            assert!(
                matches!(evaluate(&req)?,Review::Feedback { advice, .. } if advice.observation.contains("centre") && advice.experiment == rubric.paper_test())
            );
            fs::write(&runner, "#!/bin/sh\nprintf STYLE\n")?;
            fs::set_permissions(&runner, fs::Permissions::from_mode(0o700))?;
            assert!(
                matches!(evaluate(&req)?,Review::AuthoredCheck(s) if s.contains("choice you intended"))
            );
            image::GrayImage::from_pixel(90, 90, image::Luma([245])).save(&jpeg)?;
            assert!(matches!(evaluate(&req)?, Review::ClearerView(_)));
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires the pinned local model, projector and CPU runner"]
    fn measure_workshop_reviews_on_development_plates() -> Result<()> {
        let manifest = std::path::PathBuf::from(std::env::var("DLE_COACH_TEST_PACK")?);
        let runner = crate::local_runner()?;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut measurements = Vec::new();
        for (rubric, lesson, strong, style, intent) in CASES {
            for (kind, asset, intention) in [
                (
                    "example",
                    strong,
                    "I want to check whether the intended feature reads at paper size.",
                ),
                ("deliberate-style", style, intent),
                ("glare", "", "I want to check this faint drawing."),
            ] {
                let source = if kind == "glare" {
                    "research/vision/evaluation/fixtures/glare.png".to_string()
                } else {
                    format!("content/studio/{lesson}/art/{asset}.png")
                };
                let req = Request {
                    manifest: manifest.clone(),
                    drawing: root.join(&source),
                    reference: (kind == "example")
                        .then(|| root.join(format!("content/studio/{lesson}/art/{style}.png"))),
                    role: ImageRole::SubjectReference,
                    criterion: rubric.feature().into(),
                    intent: intention.into(),
                };
                let start = Instant::now();
                let outcome = run_review(
                    &req,
                    &runner,
                    &Cancel::default(),
                    Duration::from_secs(180),
                    Some(rubric),
                )?;
                let (route, text) = match outcome {
                    Review::Feedback { advice, .. } => (
                        "localized",
                        format!(
                            "{} {} {}",
                            advice.observation, advice.experiment, advice.check
                        ),
                    ),
                    Review::AuthoredCheck(text) => ("authored", text),
                    Review::ClearerView(text) => ("clearer-view", text),
                };
                measurements.push(serde_json::json!({"criterion":rubric.key(),"case":kind,"source":source,"intent":intention,"matching_reference":req.reference.is_some(),"elapsed_ms":start.elapsed().as_millis(),"route":route,"instruction":text}));
                eprintln!("{} / {kind}: {route}", rubric.key());
            }
        }
        let report = serde_json::json!({"model":"Qwen3-VL-2B-Instruct 52d6c8ff Q4_K_M","runner":"llama.cpp b12930, CPU","cases":measurements});
        fs::write(
            std::env::var("DLE_WORKSHOP_REPORT")?,
            serde_json::to_string_pretty(&report)? + "\n",
        )?;
        Ok(())
    }
}
