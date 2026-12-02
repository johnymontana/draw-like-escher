use anyhow::{Context, Result, ensure};
use std::{
    env,
    path::{Path, PathBuf},
};

/// Locate the installed pack from the executable location or an explicit authoring override.
pub fn studio_resources() -> Result<PathBuf> {
    let exe = env::current_exe().context("locate Drawing Studio executable")?;
    resource_directory(
        &exe,
        env::var_os("DLE_CURRICULUM_DIR").map(PathBuf::from),
        cfg!(debug_assertions),
    )
}

fn resource_directory(
    exe: &Path,
    override_dir: Option<PathBuf>,
    development: bool,
) -> Result<PathBuf> {
    if let Some(dir) = override_dir {
        ensure!(
            dir.is_absolute(),
            "DLE_CURRICULUM_DIR must be an absolute path"
        );
        return Ok(dir);
    }
    let prefix = exe
        .parent()
        .and_then(Path::parent)
        .context("executable must be in a bin or Contents/MacOS directory")?;
    let installed = if cfg!(target_os = "macos") {
        prefix.join("Resources/curriculum")
    } else {
        prefix.join("share/draw-like-escher/curriculum")
    };
    if installed.exists() || !development {
        return Ok(installed);
    }
    Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_and_authoring_paths_are_independent_of_cwd() {
        let dir =
            resource_directory(Path::new("/opt/studio/bin/drawing-studio"), None, false).unwrap();
        assert!(dir.is_absolute());
        assert!(dir.starts_with("/opt/studio"));
        assert!(dir.ends_with("curriculum"));
        assert!(resource_directory(Path::new("/tmp/foo"), Some("relative".into()), true).is_err());
    }
}
