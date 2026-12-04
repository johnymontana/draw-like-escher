//! The local prototype runs a trusted mtmd executable with user-selected files.
//! Call review on a background executor. Dropping a view can signal Cancel.
mod revision;
pub mod workshops;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{Read, Seek};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
use std::{env, thread};
use tempfile::tempdir;

#[derive(Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);
impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release)
    }
    pub fn cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
    fn check(&self) -> Result<()> {
        ensure!(!self.cancelled(), "Review cancelled");
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Artifact {
    file: String,
    sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: u8,
    model_version: String,
    #[serde(default)]
    workshop_criteria: Vec<String>,
    weights: Artifact,
    projector: Artifact,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImageRole {
    SubjectReference,
    EarlierStudy,
}
#[derive(Clone)]
pub struct Request {
    pub manifest: PathBuf,
    pub drawing: PathBuf,
    pub reference: Option<PathBuf>,
    pub role: ImageRole,
    pub criterion: String,
    pub intent: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Feedback {
    pub observation: String,
    pub experiment: String,
    pub check: String,
}
#[derive(Debug, Clone)]
pub enum Review {
    Feedback {
        advice: Feedback,
        model: String,
        weights_hash: String,
        projector_hash: String,
    },
    ClearerView(String),
    AuthoredCheck(String),
}

fn verify(root: &Path, artifact: &Artifact, cancel: &Cancel) -> Result<PathBuf> {
    let name = Path::new(&artifact.file);
    ensure!(
        name.components().count() == 1
            && matches!(name.components().next(), Some(Component::Normal(_)))
            && name.extension() == Some(OsStr::new("gguf")),
        "A model pack must name local GGUF files"
    );
    ensure!(
        artifact.sha256.len() == 64
            && artifact
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "Invalid model checksum"
    );
    let path = root
        .join(name)
        .canonicalize()
        .context("Locate bundled model file")?;
    ensure!(
        path.starts_with(root) && path.is_file(),
        "Model file leaves its pack directory"
    );
    let mut file = File::open(&path)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        cancel.check()?;
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    ensure!(
        format!("{:x}", hash.finalize()) == artifact.sha256,
        "Model pack checksum mismatch for {}",
        artifact.file
    );
    Ok(path)
}

pub fn local_runner() -> Result<PathBuf> {
    if let Some(path) = env::var_os("DLE_VISION_RUNNER") {
        let path = PathBuf::from(path);
        ensure!(
            path.is_absolute(),
            "DLE_VISION_RUNNER must be an absolute path"
        );
        return Ok(path);
    }
    Ok(env::current_exe()?
        .parent()
        .context("Locate studio executable")?
        .join("llama-mtmd-cli"))
}
fn stage_image(input: &Path, dir: &Path, stem: &str) -> Result<String> {
    let mut file = File::open(input).context("Open selected image")?;
    let meta = file.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= 128 * 1024 * 1024,
        "Choose a JPEG or PNG under 128 MiB"
    );
    let mut sig = [0; 8];
    file.read_exact(&mut sig).context("Read image signature")?;
    let ext = if sig == *b"\x89PNG\r\n\x1a\n" {
        "png"
    } else if sig.starts_with(&[0xff, 0xd8, 0xff]) {
        "jpg"
    } else {
        bail!("Choose a JPEG or PNG image")
    };
    let name = format!("{stem}.{ext}");
    file.rewind()?;
    let mut out = File::create(dir.join(&name))?;
    let max = 128 * 1024 * 1024;
    let written = std::io::copy(&mut file.take(max + 1), &mut out)?;
    ensure!(written <= max, "Image grew beyond the import limit");
    Ok(name)
}
// A blank exposure or a sliver confined to one edge cannot support a comparison.
fn image_check(path: &Path) -> Result<Option<&'static str>> {
    let metadata = std::fs::metadata(path)?;
    ensure!(
        metadata.is_file() && metadata.len() <= 128 * 1024 * 1024,
        "Choose a JPEG or PNG under 128 MiB"
    );
    let reader = image::ImageReader::open(path)?.with_guessed_format()?;
    ensure!(
        matches!(
            reader.format(),
            Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)
        ),
        "Choose a JPEG or PNG image"
    );
    let (width, height) = reader.into_dimensions()?;
    ensure!(
        u64::from(width) * u64::from(height) <= 50_000_000,
        "Choose a crop under 50 megapixels"
    );
    let reader = image::ImageReader::open(path)?.with_guessed_format()?;
    let preview = reader.decode()?.thumbnail(160, 160).to_luma8();
    let (w, h) = preview.dimensions();
    let mut histogram = [0usize; 256];
    for pixel in preview.pixels() {
        histogram[pixel[0] as usize] += 1
    }
    let count = (w * h) as usize;
    let percentile = |rank: usize| {
        let mut n = 0;
        histogram
            .iter()
            .position(|v| {
                n += v;
                n > rank
            })
            .unwrap_or(255) as u8
    };
    let background = percentile(count * 9 / 10);
    if background.saturating_sub(percentile(count / 200)) < 16 {
        return Ok(Some(
            "Very little tonal variation is visible. Rephotograph the page in even light or use the paper self-check.",
        ));
    }
    let mut lo = (w, h);
    let mut hi = (0, 0);
    for (x, y, pixel) in preview.enumerate_pixels() {
        if background.saturating_sub(pixel[0]) > 35 {
            lo = (lo.0.min(x), lo.1.min(y));
            hi = (hi.0.max(x), hi.1.max(y));
        }
    }
    if hi.0 < w / 5 || lo.0 > w * 4 / 5 || hi.1 < h / 5 || lo.1 > h * 4 / 5 {
        return Ok(Some(
            "The visible marks are confined to one edge. Choose a wider crop that includes the feature you want to check.",
        ));
    }
    Ok(None)
}

pub fn review(req: &Request, cancel: &Cancel) -> Result<Review> {
    review_with(req, &local_runner()?, cancel, Duration::from_secs(180))
}
fn review_with(
    req: &Request,
    runner: &Path,
    cancel: &Cancel,
    deadline: Duration,
) -> Result<Review> {
    run_review(req, runner, cancel, deadline, None)
}

pub fn review_workshop(
    req: &Request,
    workshop: workshops::Workshop,
    cancel: &Cancel,
) -> Result<Review> {
    run_review(
        req,
        &local_runner()?,
        cancel,
        Duration::from_secs(180),
        Some(workshop),
    )
}

fn run_review(
    req: &Request,
    runner: &Path,
    cancel: &Cancel,
    deadline: Duration,
    workshop: Option<workshops::Workshop>,
) -> Result<Review> {
    cancel.check()?;
    let root = req
        .manifest
        .canonicalize()
        .context("Choose a local vision-pack.json file")?;
    let f = File::open(&root)?;
    ensure!(
        f.metadata()?.len() <= 64 * 1024,
        "Model pack manifest is too large"
    );
    let pack: Manifest = serde_json::from_reader(f).context("Read vision pack manifest")?;
    ensure!(
        pack.format == 1 && !pack.model_version.trim().is_empty(),
        "Unsupported model pack"
    );
    if let Some(workshop) = workshop
        && !pack
            .workshop_criteria
            .iter()
            .any(|key| key == workshop.key())
    {
        return Ok(Review::AuthoredCheck(format!(
            "This model pack has no enabled review for this criterion. {}",
            workshop.paper_test()
        )));
    }
    let root = root.parent().context("Locate model pack directory")?;
    let tmp = tempdir()?;
    let dir = tmp.path();
    let mut images = Vec::new();
    if let Some(reference) = &req.reference {
        images.push(stage_image(reference, dir, "reference")?)
    }
    let drawing = stage_image(&req.drawing, dir, "drawing")?;
    images.push(drawing.clone());
    for image in &images {
        cancel.check()?;
        if let Some(reason) = image_check(&dir.join(image))? {
            return Ok(Review::ClearerView(reason.to_owned()));
        }
    }
    let region = if req.role == ImageRole::EarlierStudy {
        ensure!(req.reference.is_some(), "Choose the earlier drawing");
        let Some(region) = revision::locate_change(&dir.join(&images[0]), &dir.join(&images[1]))?
        else {
            return Ok(Review::AuthoredCheck("A single changed area could not be located on these two photographs. Compare the originals on paper or choose similarly framed photographs in even light.".into()));
        };
        Some(region)
    } else {
        None
    };
    let prompt = if region.is_some() {
        revision::prompt(&req.criterion, &req.intent)
    } else if let Some(workshop) = workshop {
        workshop.prompt(&req.intent, req.reference.is_some())
    } else if req.reference.is_some() {
        format!(
            "The first image is the selected matching reference. The second is the learner's drawing. Criterion: {}. Learner intent: {}. If glare or a crop obscures the feature, respond only with 'Clearer view: ' and a specific crop to provide. Otherwise respond with three short lines beginning exactly 'Observation: ', 'Try: ' and 'Check: '. Locate a visible feature, give one pencil experiment and a test on paper. Do not assign scores.",
            req.criterion, req.intent
        )
    } else {
        format!(
            "You have only a drawing. Concentrate only on marks visible on the drawing. The learner intends to work on {}. Choose one visible feature to inspect. Reply with exactly one token: CORNER, WIDTH, EDGE, or UNCLEAR. No additional words.",
            req.intent
        )
    };
    ensure!(
        runner.is_absolute() && runner.is_file(),
        "Install the optional local vision runner to request a model review"
    );
    let weights = verify(root, &pack.weights, cancel)?;
    let projector = verify(root, &pack.projector, cancel)?;
    let out = File::create(dir.join("reply"))?;
    let err = File::create(dir.join("diagnostic"))?;
    cancel.check()?;
    let mut child = Command::new(runner)
        .current_dir(dir)
        .arg("-m")
        .arg(weights)
        .arg("--mmproj")
        .arg(projector)
        .arg("--image")
        .arg(images.join(","))
        .arg("-p")
        .arg(prompt)
        .args(["-n", "160", "--temp", "0", "--seed", "1"])
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .spawn()
        .context("Start the local vision process")?;
    let start = Instant::now();
    let status = loop {
        if cancel.cancelled() || start.elapsed() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            cancel.check()?;
            bail!("Review exceeded its time limit")
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => thread::sleep(Duration::from_millis(40)),
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(err.into());
            }
        }
    };
    ensure!(
        status.success(),
        "Local vision process exited with {status}. Use the authored check or try another pack"
    );
    let mut text = String::new();
    File::open(dir.join("reply"))?
        .take(16384)
        .read_to_string(&mut text)?;
    if let Some(region) = region {
        return Ok(revision::answer(&text, region, pack));
    }
    if let Some(workshop) = workshop {
        return workshop.answer(&text, &dir.join(drawing), pack);
    }
    if req.reference.is_none() {
        // Drawing alone cannot establish a likeness. Only an authored inspection
        // cue can reach the learner on this path, even if a model ignores its prompt.
        return Ok(Review::AuthoredCheck(match text.trim() {
            "CORNER"=>"Trace one corner on your page. Put dots on its two ends, then draw the turn again.",
            "WIDTH"=>"Mark where the empty shape is widest on the drawing. Compare that mark with the subject if it is available.",
            "EDGE"=>"Cover the rest of the drawing. Follow one edge with a finger and name the first change in direction.",
            _=>"Use the criterion below to inspect your own drawing. Add the matching reference for a comparison of likeness."
        }.to_owned()));
    }
    Ok(parse(&text, pack))
}
fn parse(text: &str, pack: Manifest) -> Review {
    let mut lines = text.lines().map(str::trim).filter(|s| !s.is_empty());
    let first = lines.next().unwrap_or_default();
    if let Some(why) = first
        .strip_prefix("Clearer view:")
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Review::ClearerView(why.to_owned());
    }
    let get = |s: Option<&str>, prefix: &str| {
        s.and_then(|s| s.strip_prefix(prefix))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    match (get(Some(first),"Observation:"), get(lines.next(),"Try:"), get(lines.next(),"Check:")) {
        (Some(observation),Some(experiment),Some(check)) if lines.next().is_none()=>Review::Feedback{advice:Feedback{observation,experiment,check},model:pack.model_version,weights_hash:pack.weights.sha256,projector_hash:pack.projector.sha256},
        _=>Review::AuthoredCheck("The model did not return a complete observation, pencil experiment and check. Use the authored check on this screen.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    pub(super) fn fixture(root: &Path, program: &str) -> (Request, PathBuf) {
        let gguf = serde_json::json!({"file":"test.gguf","sha256":format!("{:x}",Sha256::digest(b"fixture"))});
        fs::write(root.join("test.gguf"), b"fixture").unwrap();
        fs::write(
            root.join("vision-pack.json"),
            serde_json::json!({"format":1,"model_version":"test","weights":gguf,"projector":gguf})
                .to_string(),
        )
        .unwrap();
        let file = root.join("a,comma.png");
        image::GrayImage::from_fn(32, 32, |x, _| {
            image::Luma([if x % 4 == 0 { 0 } else { 255 }])
        })
        .save(&file)
        .unwrap();
        let runner = root.join("runner");
        fs::write(&runner, format!("#!/bin/sh\n{program}\n")).unwrap();
        fs::set_permissions(&runner, fs::Permissions::from_mode(0o700)).unwrap();
        (
            Request {
                manifest: root.join("vision-pack.json"),
                drawing: file.clone(),
                reference: Some(file),
                role: ImageRole::SubjectReference,
                criterion: "opening".into(),
                intent: String::new(),
            },
            runner,
        )
    }
    #[test]
    fn uses_only_named_inputs_and_keeps_try_check_together() -> Result<()> {
        let tmp = tempdir()?;
        let (mut req, runner) = fixture(
            tmp.path(),
            "test -f reference.png && test -f drawing.png && test \"$6\" = reference.png,drawing.png || exit 2\nprintf 'Observation: upper corner\\nTry: place a dot\\nCheck: compare its height\\n'",
        );
        assert!(matches!(
            review_with(&req, &runner, &Cancel::default(), Duration::from_secs(2))?,
            Review::Feedback { .. }
        ));
        // Same worker path remains usable after a child exits unsuccessfully.
        req.reference = None;
        assert!(review_with(&req, &runner, &Cancel::default(), Duration::from_secs(2)).is_err());
        req.reference = Some(req.drawing.clone());
        assert!(review_with(&req, &runner, &Cancel::default(), Duration::from_secs(2)).is_ok());
        fs::write(tmp.path().join("test.gguf"), b"changed")?;
        assert!(
            review_with(&req, &runner, &Cancel::default(), Duration::from_secs(2))
                .unwrap_err()
                .to_string()
                .contains("checksum")
        );
        Ok(())
    }
    #[test]
    fn cancels_running_child_and_rejects_incomplete_feedback() -> Result<()> {
        let tmp = tempdir()?;
        let (req, runner) = fixture(tmp.path(), "exec sleep 15");
        let cancel = Cancel::default();
        let signal = cancel.clone();
        let job =
            std::thread::spawn(move || review_with(&req, &runner, &signal, Duration::from_secs(6)));
        std::thread::sleep(Duration::from_millis(100));
        cancel.cancel();
        assert!(
            job.join()
                .unwrap()
                .unwrap_err()
                .to_string()
                .contains("cancel")
        );
        for (reply, clear) in [
            ("The mug looks nice.", false),
            ("Clearer view: include the entire handle", true),
        ] {
            let (req, runner) = fixture(tmp.path(), &format!("echo '{reply}'"));
            let r = review_with(&req, &runner, &Cancel::default(), Duration::from_secs(2))?;
            assert!(matches!(r, Review::ClearerView(_)) == clear);
            assert!(!matches!(r, Review::Feedback { .. }));
        }
        Ok(())
    }
    #[test]
    fn drawing_alone_cannot_display_a_model_likeness_claim() -> Result<()> {
        let tmp = tempdir()?;
        let (mut req, runner) = fixture(
            tmp.path(),
            "echo 'Observation: Different from the reference'",
        );
        req.reference = None;
        match review_with(&req, &runner, &Cancel::default(), Duration::from_secs(2))? {
            Review::AuthoredCheck(s) => assert!(!s.contains("Different from")),
            other => panic!("Expected an authored inspection cue, got {other:?}"),
        }
        Ok(())
    }
    #[test]
    fn revision_needs_two_distinct_drawings_and_compares_marks() -> Result<()> {
        let tmp = tempdir()?;
        let (mut req, runner) = fixture(tmp.path(), "exit 99");
        req.role = ImageRole::EarlierStudy;
        let duration = Duration::from_secs(2);
        assert!(matches!(
            review_with(&req, &runner, &Cancel::default(), duration)?,
            Review::AuthoredCheck(_)
        ));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/vision");
        req.reference = Some(root.join("cases/rounded.png"));
        req.drawing = root.join("evaluation/fixtures/located.png");
        fs::write(
            &runner,
            "#!/bin/sh\ncase \"$8\" in *'earlier and later drawings'*) echo MIDDLE_RIGHT;; *) exit 3;; esac\n",
        )?;
        match review_with(&req, &runner, &Cancel::default(), duration)? {
            Review::Feedback { advice, .. } => assert!(advice.observation.contains("middle right")),
            other => panic!("Expected a located change, got {other:?}"),
        }
        fs::write(&runner, "#!/bin/sh\necho TOP_LEFT\n")?;
        assert!(matches!(
            review_with(&req, &runner, &Cancel::default(), duration)?,
            Review::AuthoredCheck(_)
        ));
        req.reference = None;
        assert!(review_with(&req, &runner, &Cancel::default(), duration).is_err());
        Ok(())
    }
    #[test]
    fn glare_and_edge_only_crop_request_more_information() -> Result<()> {
        let tmp = tempdir()?;
        let (req, runner) = fixture(tmp.path(), "exit 99");
        image::GrayImage::from_pixel(32, 32, image::Luma([252])).save(&req.drawing)?;
        assert!(matches!(
            review_with(&req, &runner, &Cancel::default(), Duration::from_secs(1))?,
            Review::ClearerView(_)
        ));
        let p =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/vision/cases/cropped.png");
        assert!(image_check(&p)?.is_some());
        Ok(())
    }
    #[test]
    #[ignore = "requires DLE_COACH_TEST_PACK and the optional local runner"]
    fn compare_two_drawings_with_local_pack() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/vision");
        let req = Request {
            manifest: env::var_os("DLE_COACH_TEST_PACK")
                .context("Set DLE_COACH_TEST_PACK")?
                .into(),
            reference: Some(root.join("cases/rounded.png")),
            drawing: root.join("evaluation/fixtures/located.png"),
            role: ImageRole::EarlierStudy,
            criterion: "Compare the shape of the space within the mug handle.".into(),
            intent: "I want to compare the edge on the right.".into(),
        };
        println!("Revision pair: {:?}", review(&req, &Cancel::default())?);
        Ok(())
    }
    #[test]
    #[ignore = "requires DLE_COACH_TEST_PACK and the optional local runner"]
    fn drawing_only_routes_real_output_to_authored_check() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let req = Request {
            manifest: env::var_os("DLE_COACH_TEST_PACK")
                .context("Set DLE_COACH_TEST_PACK")?
                .into(),
            drawing: root.join("research/vision/cases/rounded.png"),
            reference: None,
            role: ImageRole::SubjectReference,
            criterion: "Mark the opening".into(),
            intent: "Draw a flat edge".into(),
        };
        let outcome = review(&req, &Cancel::default())?;
        assert!(matches!(outcome, Review::AuthoredCheck(_)), "{outcome:?}");
        Ok(())
    }
    #[test]
    #[ignore = "requires DLE_COACH_TEST_PACK and the optional local runner"]
    fn selected_model_runs_on_real_pair() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let req = Request {
            manifest: env::var_os("DLE_COACH_TEST_PACK")
                .context("Set DLE_COACH_TEST_PACK")?
                .into(),
            drawing: root.join("research/vision/cases/rounded.png"),
            reference: Some(root.join("content/studio/mug/art/study.png")),
            role: ImageRole::SubjectReference,
            criterion: "Can you locate the widest span of the handle opening?".into(),
            intent: "Observe the opening.".into(),
        };
        println!("{:?}", review(&req, &Cancel::default())?);
        Ok(())
    }
}
