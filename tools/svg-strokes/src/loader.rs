//! Check a demonstration file with the studio's own curriculum loader, through its public
//! validation entry point (`Demonstration::from_json`), so a file passes here exactly when it
//! would pass in a real lesson.
use anyhow::{Context, Result};
use std::{fs, path::Path};
use studio_curriculum::Demonstration;

/// Load `json` as a demonstration through the curriculum loader. The error is the loader's
/// message, which names the failing entry.
pub fn check(json: &[u8]) -> Result<Demonstration> {
    Demonstration::from_json(json)
}

/// Check a demonstration file on disk.
pub fn check_file(file: &Path) -> Result<Demonstration> {
    let bytes = fs::read(file).with_context(|| format!("reading {}", file.display()))?;
    check(&bytes)
}
