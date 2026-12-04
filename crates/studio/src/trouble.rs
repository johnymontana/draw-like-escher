//! Errors from the sketchbook's storage, told in plain words. The main message carries no file
//! paths and no internal names; the full chain, paths included, goes to the log and to a
//! details line a person can copy for support (I-craft-wording).

/// What the learner reads. The full chain is written to the log.
pub(crate) fn plain(error: &anyhow::Error) -> String {
    eprintln!("Drawing Studio: {}", details(error));
    plain_words(error)
}

/// The full chain, file paths included, for someone helping with the installation.
pub(crate) fn details(error: &anyhow::Error) -> String {
    format!("{error:#}")
}

fn plain_words(error: &anyhow::Error) -> String {
    let chain: Vec<String> = error.chain().map(ToString::to_string).collect();
    let any = |needles: &[&str]| {
        chain
            .iter()
            .any(|message| needles.iter().any(|needle| message.contains(needle)))
    };
    if any(&["Relate engine", "RELATE_LIB", "librelate", "ABI version"]) {
        return "The part of the studio that keeps your sketchbook could not start. \
                Installing Drawing Studio again usually fixes this."
            .into();
    }
    if any(&["selected library is unavailable"]) {
        return "The sketchbook you chose to open is not where it was. Connect the drive it is \
                kept on, or choose Use original library on next launch in Sketchbook archives."
            .into();
    }
    if any(&["already open in another studio"]) {
        return "Your sketchbook is already open in another Drawing Studio window. Close that \
                window, then try again."
            .into();
    }
    let kept: Vec<&str> = chain
        .iter()
        .map(String::as_str)
        .filter(|message| !names_a_file(message))
        .collect();
    if kept.is_empty() {
        "Something the studio needs could not be read.".into()
    } else {
        kept.join(": ")
    }
}

/// Whether a message names a file or folder: an absolute or home path, a file URL or a
/// Windows path.
fn names_a_file(message: &str) -> bool {
    message.split_whitespace().any(|word| {
        let word = word.trim_matches(|c: char| "'\"()[]{},;:.".contains(c));
        word.starts_with('/')
            || word.starts_with("~/")
            || word.starts_with("file:")
            || word.contains(":\\")
            || word.starts_with("\\\\")
            || word.matches('/').count() >= 2
    })
}

#[cfg(test)]
mod tests {
    use super::{details, plain_words};
    use anyhow::{Context, anyhow};

    #[test]
    fn a_missing_engine_is_told_without_its_path() {
        let error = Err::<(), _>(anyhow!(
            "dlopen(/Applications/Drawing Studio.app/Contents/Frameworks/librelate_ffi.dylib, 0x0005): image not found"
        ))
        .context(
            "Open embedded Relate engine at /Applications/Drawing Studio.app/Contents/Frameworks/librelate_ffi.dylib. Install librelate_ffi or set RELATE_LIB to its absolute path",
        )
        .unwrap_err();
        let words = plain_words(&error);
        assert!(words.starts_with("The part of the studio that keeps your sketchbook"));
        for hidden in ["/", "Relate", "RELATE_LIB", "dylib", "librelate"] {
            assert!(!words.contains(hidden), "{words}");
        }
        // The path stays available for support.
        assert!(details(&error).contains("/Contents/Frameworks/librelate_ffi.dylib"));
    }

    #[test]
    fn a_moved_sketchbook_and_a_second_window_are_told_plainly() {
        let moved = anyhow!(
            "The selected library is unavailable at /Volumes/Backup/sketchbook. Connect its volume or choose the original library."
        );
        let words = plain_words(&moved);
        assert!(words.contains("Connect the drive") && !words.contains("/Volumes"));
        let locked = Err::<(), _>(anyhow!("Resource temporarily unavailable (os error 35)"))
            .context("This learner library is already open in another studio")
            .unwrap_err();
        assert!(plain_words(&locked).contains("already open in another Drawing Studio window"));
    }

    #[test]
    fn other_errors_keep_their_words_and_drop_lines_that_name_files() {
        let error = Err::<(), _>(anyhow!(
            "Open printable image /Users/learner/Library/Application Support/drawing-studio/media/3f.png"
        ))
        .context("Could not find the photo")
        .unwrap_err();
        assert_eq!(plain_words(&error), "Could not find the photo");
        let only_path = anyhow!("C:\\Users\\learner\\AppData\\sketchbook missing");
        assert_eq!(
            plain_words(&only_path),
            "Something the studio needs could not be read."
        );
        assert_eq!(
            plain_words(&anyhow!("Enter the reader’s feedback")),
            "Enter the reader’s feedback"
        );
    }
}
