//! The operating system's reduce-motion setting (I-demo-format-gaps).
//!
//! The studio keeps its own reduced-motion setting under the display controls. When the system
//! asks for reduced motion the studio follows it too, so demonstrations show their stills and
//! the studio clock shows its time in words, whatever the studio's own setting says.
//!
//! - macOS: `NSWorkspace.accessibilityDisplayShouldReduceMotion` (System Settings >
//!   Accessibility > Display > Reduce motion), asked through the Objective-C runtime that the
//!   windowing layer already links, so no dependency is added.
//! - Linux: GNOME's `org.gnome.desktop.interface enable-animations`, read with `gsettings`
//!   when it is installed. Other desktops are not read.
//! - Elsewhere, or when the setting cannot be read, the studio cannot tell and follows only
//!   its own setting.

/// Whether the system asks for reduced motion, or `None` when the studio cannot tell.
///
/// Debug builds only: `DLE_STUDIO_SYSTEM_REDUCE_MOTION=1` (or `0`) stands in for the system
/// setting, so the behaviour can be checked without changing the computer's settings.
pub(crate) fn reduce_motion() -> Option<bool> {
    #[cfg(debug_assertions)]
    if let Some(forced) = stand_in(std::env::var("DLE_STUDIO_SYSTEM_REDUCE_MOTION").ok()) {
        return Some(forced);
    }
    platform()
}

/// The debug stand-in's value: `1` or `true` asks for reduced motion, `0` or `false` does not.
#[cfg(debug_assertions)]
fn stand_in(value: Option<String>) -> Option<bool> {
    match value?.trim() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
fn platform() -> Option<bool> {
    use std::ffi::{c_char, c_void};
    type Id = *mut c_void;
    type Sel = *mut c_void;
    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Sel;
        fn objc_msgSend();
    }
    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {}
    // SAFETY: objc_getClass and sel_registerName take NUL-terminated names and return null or a
    // valid class or selector. objc_msgSend is called through the exact signatures of the two
    // methods sent: +[NSWorkspace sharedWorkspace] returns an object, and
    // -[NSWorkspace accessibilityDisplayShouldReduceMotion] returns a BOOL, one byte on both
    // Apple architectures. Neither takes arguments, allocates for the caller or needs the main
    // thread, and the shared workspace is never released.
    unsafe {
        let class = objc_getClass(c"NSWorkspace".as_ptr());
        if class.is_null() {
            return None;
        }
        let send = objc_msgSend as unsafe extern "C" fn();
        let object = std::mem::transmute::<
            unsafe extern "C" fn(),
            unsafe extern "C" fn(Id, Sel) -> Id,
        >(send);
        let workspace = object(class, sel_registerName(c"sharedWorkspace".as_ptr()));
        if workspace.is_null() {
            return None;
        }
        let flag = std::mem::transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel) -> i8>(
            send,
        );
        let selector = sel_registerName(c"accessibilityDisplayShouldReduceMotion".as_ptr());
        Some(flag(workspace, selector) != 0)
    }
}

#[cfg(target_os = "linux")]
fn platform() -> Option<bool> {
    let out = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    match String::from_utf8_lossy(&out.stdout).trim() {
        "false" => Some(true),
        "true" => Some(false),
        _ => None,
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn platform() -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    /// On a Mac the setting can always be read, and it agrees with the stored preference that
    /// System Settings writes, when that has ever been written.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_mac_setting_is_read_and_matches_system_settings() {
        let read = super::platform().expect("macOS answers whether to reduce motion");
        let stored = std::process::Command::new("defaults")
            .args(["read", "com.apple.universalaccess", "reduceMotion"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim() == "1");
        if let Some(stored) = stored {
            assert_eq!(read, stored);
        }
        println!("macOS reduce motion: {read}, stored preference: {stored:?}");
    }

    #[cfg(debug_assertions)]
    #[test]
    fn a_debug_build_can_stand_in_for_the_system_setting() {
        assert_eq!(super::stand_in(Some("1".into())), Some(true));
        assert_eq!(super::stand_in(Some(" false ".into())), Some(false));
        assert_eq!(super::stand_in(Some("maybe".into())), None);
        assert_eq!(super::stand_in(None), None);
    }
}
