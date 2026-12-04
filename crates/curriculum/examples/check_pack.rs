//! Load a lesson pack the way the studio does and report what it holds, or why it fails.
//!
//! cargo run --locked --offline -p studio-curriculum --example check_pack -- <pack directory>
use studio_curriculum::Pack;

fn main() {
    let Some(dir) = std::env::args_os().nth(1) else {
        eprintln!("usage: check_pack <pack directory>");
        std::process::exit(2);
    };
    match Pack::load(&dir) {
        Ok(pack) => {
            let demos: usize = pack.lessons.iter().map(|l| l.demos.len()).sum();
            let strokes: usize = pack
                .lessons
                .iter()
                .flat_map(|l| &l.demos)
                .map(|d| d.demonstration.strokes.len())
                .sum();
            println!(
                "format {}: {} skills, {} lessons, {} steps, {} demonstrations ({} strokes)",
                pack.format_version,
                pack.skills.len(),
                pack.lessons.len(),
                pack.lessons.iter().map(|l| l.steps.len()).sum::<usize>(),
                demos,
                strokes
            );
        }
        Err(err) => {
            eprintln!("{err:#}");
            std::process::exit(1);
        }
    }
}
