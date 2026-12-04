//! Every Rust crate compiled into a package has a licence notice. The packager writes the
//! notice file with packaging/notices.py; this runs its checks, which generate the notices
//! for every packaged target from the locked, offline dependency set. The same run checks
//! the Relate engine's notice against its inventory (packaging/engine_notices.py) and the
//! assembler's other rules, such as a release stopping without the macOS 26 icon.

use std::path::Path;
use std::process::Command;

#[test]
fn every_compiled_crate_has_a_licence_notice() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new("python3")
        .args([
            "-m",
            "unittest",
            "discover",
            "-s",
            "packaging",
            "-p",
            "test_*.py",
        ])
        .current_dir(&root)
        .env(
            "CARGO",
            std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()),
        )
        .output()
        .expect("python3 runs the packaging checks");
    assert!(
        output.status.success(),
        "packaging checks failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
