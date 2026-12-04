//! Convert lesson-art SVG sources into demonstration stroke files (lesson format 2), offline.
//!
//! ```sh
//! S="cargo run --offline --locked --manifest-path tools/svg-strokes/Cargo.toml --"
//! $S list   content/studio/foundations/marks/art/taper.svg
//! $S draft  content/studio/foundations/marks/art/taper.svg --plan drafts/taper.strokes.json
//! $S build  drafts/taper.strokes.json
//! $S check  drafts/taper.demo.json
//! $S survey content/studio
//! ```
//!
//! `draft` writes a stroke plan (a JSON sidecar listing every shape of the art) and builds a
//! first-draft demonstration from it. An author edits the plan for order, direction, speed,
//! pressure, captions and stills, and runs `build` again; no Rust changes are needed. Every
//! file written is first loaded by the studio's own curriculum loader. Authoring guide:
//! content/schema/DEMONSTRATION_AUTHORING.md.
mod demo;
mod geom;
mod loader;
mod marks;
mod plan;
mod svg;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, bail};
use plan::{Plan, build, candidates, draft, draft_stills};
use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};
use svg::Art;

const USAGE: &str = "usage:
  svg-strokes list   <art.svg>
  svg-strokes draft  <art.svg> [--plan <name.strokes.json>] [--force]
  svg-strokes build  <name.strokes.json> [--out <name.demo.json>]
  svg-strokes check  <name.demo.json>...
  svg-strokes survey <folder or art.svg>...";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("list") => list(&args[1..]),
        Some("draft") => draft_cmd(&args[1..]),
        Some("build") => build_cmd(&args[1..]),
        Some("check") => check_cmd(&args[1..]),
        Some("survey") => survey(&args[1..]),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

/// `--name value` options, and `--name` alone for a flag with an empty value.
type Options = Vec<(String, String)>;

/// Positional arguments and options.
fn parse(args: &[String], flags: &[&str]) -> Result<(Vec<String>, Options)> {
    let mut positional = Vec::new();
    let mut options = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if let Some(name) = a.strip_prefix("--") {
            if flags.contains(&name) {
                options.push((name.to_string(), String::new()));
            } else {
                let Some(v) = it.next() else {
                    bail!("--{name} needs a value\n{USAGE}")
                };
                options.push((name.to_string(), v.clone()));
            }
        } else {
            positional.push(a.clone());
        }
    }
    Ok((positional, options))
}

fn option<'a>(options: &'a [(String, String)], name: &str) -> Option<&'a str> {
    options
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

fn one(positional: &[String]) -> Result<PathBuf> {
    match positional {
        [one] => Ok(PathBuf::from(one)),
        _ => bail!("{USAGE}"),
    }
}

/// `a` relative to the folder holding `b`, as a slash-separated path when possible.
fn relative(a: &Path, from_dir: &Path) -> String {
    let abs = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let (a, base) = (abs(a), abs(from_dir));
    let (ac, bc): (Vec<_>, Vec<_>) = (a.components().collect(), base.components().collect());
    let common = ac.iter().zip(&bc).take_while(|(x, y)| x == y).count();
    if common == 0 {
        return a.display().to_string();
    }
    let mut parts: Vec<String> = vec!["..".into(); bc.len() - common];
    parts.extend(
        ac[common..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    parts.join("/")
}

fn stem(file: &Path) -> String {
    file.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "demonstration".into())
}

fn list(args: &[String]) -> Result<()> {
    let (positional, _) = parse(args, &[])?;
    let file = one(&positional)?;
    let art = Art::read(&file)?;
    let plan = draft(&art, String::new(), &stem(&file))?;
    println!(
        "{}: viewBox {} {} {} {}, {} shapes",
        file.display(),
        art.view[0],
        art.view[1],
        art.view[2],
        art.view[3],
        art.elements.len()
    );
    println!("shape  parts  length  draft      description");
    for m in candidates(&plan, &art)? {
        println!(
            "{:>5}  {:>5}  {:>6.0}  {:<9}  {}{}",
            m.reference(),
            m.pieces.len(),
            m.length(),
            if m.skip.is_some() {
                "left out"
            } else {
                "drawn"
            },
            m.note,
            m.skip
                .as_ref()
                .map(|s| format!(" (left out: {s})"))
                .unwrap_or_default()
        );
    }
    Ok(())
}

/// The demonstration file a plan writes to.
fn out_path(plan_file: &Path, plan: &Plan, flag: Option<&str>) -> PathBuf {
    if let Some(f) = flag {
        return PathBuf::from(f);
    }
    let dir = plan_file.parent().unwrap_or(Path::new("."));
    if let Some(out) = &plan.out {
        return dir.join(out);
    }
    let name = plan_file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match name.strip_suffix(".strokes.json") {
        Some(base) => dir.join(format!("{base}.demo.json")),
        None => plan_file.with_extension("demo.json"),
    }
}

fn read_plan(file: &Path) -> Result<(Plan, Art)> {
    let text = fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    let plan: Plan = serde_json::from_str(&text)
        .with_context(|| format!("{} is not a stroke plan", file.display()))?;
    let svg = file.parent().unwrap_or(Path::new(".")).join(&plan.svg);
    let art = Art::read(&svg)?;
    Ok((plan, art))
}

/// Build, check with the loader, and write. Returns a one-line summary.
fn build_and_write(plan: &Plan, art: &Art, out: &Path) -> Result<String> {
    let built = build(plan, art)?;
    let json = built.demo.to_json();
    let loaded = loader::check(json.as_bytes())
        .with_context(|| "the curriculum loader refuses the result".to_string())?;
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    fs::write(out, &json).with_context(|| format!("writing {}", out.display()))?;
    let backdrop = match loaded.backdrop.len() {
        0 => String::new(),
        n => format!(" and {n} backdrop marks"),
    };
    Ok(format!(
        "{}: {} strokes{backdrop}, {} stills, {:.1} s, plate {} by {}; loads under format 2",
        out.display(),
        loaded.strokes.len(),
        loaded.stills.len(),
        loaded.end_ms() as f64 / 1000.,
        loaded.plate.width,
        loaded.plate.height
    ))
}

fn draft_cmd(args: &[String]) -> Result<()> {
    let (positional, options) = parse(args, &["force"])?;
    let svg_file = one(&positional)?;
    let plan_file = match option(&options, "plan") {
        Some(p) => PathBuf::from(p),
        None => svg_file.with_file_name(format!("{}.strokes.json", stem(&svg_file))),
    };
    if plan_file.exists() && option(&options, "force").is_none() {
        bail!(
            "{} exists; edit it and run `build`, or pass --force to replace it",
            plan_file.display()
        );
    }
    let art = Art::read(&svg_file)?;
    let plan_dir = plan_file.parent().unwrap_or(Path::new("."));
    if !plan_dir.as_os_str().is_empty() {
        fs::create_dir_all(plan_dir)?;
    }
    let mut plan = draft(&art, relative(&svg_file, plan_dir), &stem(&svg_file))?;
    let drawn = plan.strokes.iter().filter(|e| !e.skip).count();
    let result = build(&plan, &art).map(|b| {
        plan.stills = draft_stills(&b.demo);
        b.demo.strokes.len()
    });
    fs::write(&plan_file, serde_json::to_string_pretty(&plan)? + "\n")?;
    println!(
        "{}: {} shapes, {drawn} drawn in the draft",
        plan_file.display(),
        plan.strokes.len()
    );
    let strokes = result?;
    if strokes > studio_curriculum::demo::MAX_STROKES {
        bail!(
            "the draft has {strokes} strokes, over the budget of {}; mark shapes \"skip\": true \
             in {} and run build",
            studio_curriculum::demo::MAX_STROKES,
            plan_file.display()
        );
    }
    let out = out_path(&plan_file, &plan, None);
    println!("{}", build_and_write(&plan, &art, &out)?);
    println!(
        "The still texts are placeholders: write a text step for each before a lesson uses it."
    );
    Ok(())
}

fn build_cmd(args: &[String]) -> Result<()> {
    let (positional, options) = parse(args, &[])?;
    let plan_file = one(&positional)?;
    let (plan, art) = read_plan(&plan_file)?;
    let out = out_path(&plan_file, &plan, option(&options, "out"));
    println!("{}", build_and_write(&plan, &art, &out)?);
    Ok(())
}

fn check_cmd(args: &[String]) -> Result<()> {
    let (positional, _) = parse(args, &[])?;
    if positional.is_empty() {
        bail!("{USAGE}");
    }
    let mut failed = 0;
    for f in &positional {
        match loader::check_file(Path::new(f)) {
            Ok(d) => println!(
                "{f}: {} strokes, {} stills; loads under format 2",
                d.strokes.len(),
                d.stills.len()
            ),
            Err(e) => {
                println!("{f}: refused: {e:#}");
                failed += 1;
            }
        }
    }
    if failed > 0 {
        bail!("{failed} file(s) refused");
    }
    Ok(())
}

fn svg_files(root: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if root.is_file() {
        out.push(root.to_path_buf());
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(root)
        .with_context(|| format!("reading {}", root.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            svg_files(&p, out)?;
        } else if p.extension().is_some_and(|e| e == "svg") {
            out.push(p);
        }
    }
    Ok(())
}

/// Draft every SVG under the given folders in memory, check each draft with the loader, and
/// report. Writes nothing.
fn survey(args: &[String]) -> Result<()> {
    let (positional, _) = parse(args, &[])?;
    if positional.is_empty() {
        bail!("{USAGE}");
    }
    let mut files = Vec::new();
    for p in &positional {
        svg_files(Path::new(p), &mut files)?;
    }
    let (mut shapes, mut paths, mut drawn, mut strokes, mut loads, mut over) = (0, 0, 0, 0, 0, 0);
    let mut failures = Vec::new();
    println!("strokes  drawn/shapes  result     file");
    for f in &files {
        let art = match Art::read(f) {
            Ok(a) => a,
            Err(e) => {
                failures.push(format!("{}: {e:#}", f.display()));
                continue;
            }
        };
        shapes += art.elements.len();
        paths += art.elements.iter().filter(|e| e.tag == "path").count();
        let mut plan = draft(&art, String::new(), &stem(f))?;
        let n_drawn = plan.strokes.iter().filter(|e| !e.skip).count();
        drawn += n_drawn;
        let outcome = build(&plan, &art).and_then(|b| {
            plan.stills = draft_stills(&b.demo);
            let b = build(&plan, &art)?;
            let n = b.demo.strokes.len();
            Ok((n, loader::check(b.demo.to_json().as_bytes())))
        });
        let (n, result) = match outcome {
            Ok((n, Ok(_))) => {
                loads += 1;
                (n, "loads".to_string())
            }
            Ok((n, Err(_))) if n > studio_curriculum::demo::MAX_STROKES => {
                over += 1;
                (n, "over budget".to_string())
            }
            Ok((n, Err(e))) => {
                failures.push(format!("{}: {e:#}", f.display()));
                (n, "refused".to_string())
            }
            Err(e) if n_drawn == 0 => {
                let _ = e;
                (0, "no marks".to_string())
            }
            Err(e) => {
                failures.push(format!("{}: {e:#}", f.display()));
                (0, "error".to_string())
            }
        };
        strokes += n;
        println!(
            "{n:>7}  {:>5}/{:<6}  {result:<11}{}",
            n_drawn,
            art.elements.len(),
            f.display()
        );
    }
    println!(
        "{} SVG files, {shapes} shapes ({paths} <path> elements), {drawn} drawn in drafts, \
         {strokes} strokes; {loads} drafts load under format 2, {over} over the {}-stroke budget",
        files.len(),
        studio_curriculum::demo::MAX_STROKES
    );
    for f in &failures {
        println!("problem: {f}");
    }
    Ok(())
}
