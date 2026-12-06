//! A learner carries explicitly selected images to the same offline coach used by the native UI.
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use studio_coach::{Cancel, ImageRole, Request, Review, workshops::Workshop};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Exchange {
    format: String,
    request_id: String,
    lesson: String,
    criterion: String,
    intent: String,
    role: String,
    drawing: String,
    reference: Option<String>,
}

fn stage(dir: &Path, name: &str, data: &str) -> Result<PathBuf> {
    let (header, encoded) = data.split_once(',').context("Choose a PNG or JPEG")?;
    let ext = match header {
        "data:image/png;base64" => "png",
        "data:image/jpeg;base64" => "jpg",
        _ => bail!("Choose a PNG or JPEG"),
    };
    ensure!(
        encoded.len() <= 32 * 1024 * 1024,
        "The selected image exceeds 24 MiB"
    );
    let bytes = STANDARD.decode(encoded).context("Read the image bytes")?;
    let path = dir.join(format!("{name}.{ext}"));
    std::fs::write(&path, bytes)?;
    Ok(path)
}

/// Handle the argument before creating a GPUI window or opening a learner library.
pub(crate) fn run(args: &[std::ffi::OsString]) -> Result<()> {
    ensure!(
        args.len() == 3,
        "Usage: drawing-studio --review-exchange REQUEST.json VISION-PACK.json RESULT.json"
    );
    let input = std::fs::File::open(&args[0]).context("Open the exported browser request")?;
    ensure!(
        input.metadata()?.len() <= 65 * 1024 * 1024,
        "Review request exceeds 65 MiB"
    );
    let req: Exchange = serde_json::from_reader(std::io::BufReader::new(input))?;
    ensure!(
        req.format == "drawing-studio.review-request/1",
        "Unsupported review request"
    );
    let id =
        studio_library::Uuid::parse_str(&req.request_id).context("Missing browser request ID")?;
    ensure!(
        !id.is_nil()
            && !req.criterion.is_empty()
            && req.criterion.len() <= 8192
            && req.intent.len() <= 8192,
        "Invalid criterion or intent"
    );
    let role = match req.role.as_str() {
        "subject" => ImageRole::SubjectReference,
        "earlier" => ImageRole::EarlierStudy,
        _ => bail!("Unrecognized review role"),
    };
    let workshop = Workshop::for_lesson(&req.lesson);
    ensure!(
        role == ImageRole::EarlierStudy || req.lesson == "mug" || workshop.is_some(),
        "This lesson has an authored check only"
    );
    let tmp = tempfile::tempdir()?;
    let request = Request {
        manifest: PathBuf::from(&args[1]),
        drawing: stage(tmp.path(), "drawing", &req.drawing)?,
        reference: req
            .reference
            .as_ref()
            .map(|s| stage(tmp.path(), "reference", s))
            .transpose()?,
        role,
        criterion: req.criterion,
        intent: req.intent,
    };
    let output = PathBuf::from(&args[2]);
    ensure!(!output.exists(), "Choose a new filename for the result");
    let review = if let Some(w) = workshop.filter(|_| role == ImageRole::SubjectReference) {
        studio_coach::review_workshop(&request, w, &Cancel::default())?
    } else {
        studio_coach::review(&request, &Cancel::default())?
    };
    let result: Value = match review {
        Review::Feedback {
            advice,
            model,
            weights_hash,
            projector_hash,
        } => {
            json!({"kind":"feedback","advice":advice,"model":model,"weights_hash":weights_hash,"projector_hash":projector_hash})
        }
        Review::ClearerView(text) => json!({"kind":"clearer","message":text}),
        Review::AuthoredCheck(text) => json!({"kind":"authored","message":text}),
    };
    let target = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut f = tempfile::NamedTempFile::new_in(target)?;
    serde_json::to_writer(
        &mut f,
        &json!({"format":"drawing-studio.review-result/1","request_id":req.request_id,"result":result}),
    )?;
    f.flush()?;
    f.as_file().sync_all()?;
    f.persist_noclobber(output)
        .context("Write the new result file")?;
    Ok(())
}
