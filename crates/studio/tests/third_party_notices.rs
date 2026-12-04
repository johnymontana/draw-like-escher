//! Every Rust crate compiled into a package has a licence notice. The packager writes the
//! notice file with packaging/notices.py; this runs its checks, which generate the notices
//! for every packaged target from the locked, offline dependency set.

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
            "test_notices.py",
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
        "packaging/test_notices.py failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
