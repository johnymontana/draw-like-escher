//! Learner-owned letter layout. Swapping two letters across rooms preserves every
//! context-specific command without introducing a collision in another room.
use anyhow::{Context as _, Result};
use gpui::{App, Global, KeyBinding};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const ALPHABET: &str = "abcdefghijklmnopqrstuvwxyz";
const LETTERS: [&str; 26] = [
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
    "t", "u", "v", "w", "x", "y", "z",
];

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct LetterLayout {
    pub(crate) enabled: bool,
    /// In default-letter order. A bijection also makes undoing a swap unambiguous.
    layout: String,
}

impl Default for LetterLayout {
    fn default() -> Self {
        Self {
            enabled: true,
            layout: ALPHABET.to_owned(),
        }
    }
}

impl LetterLayout {
    fn path() -> Result<PathBuf> {
        Ok(studio_library::data_directory()?.join("shortcuts.json"))
    }

    fn load() -> Self {
        let read =
            || -> Result<Self> { Ok(serde_json::from_slice(&std::fs::read(Self::path()?)?)?) };
        let mut settings = read().unwrap_or_default();
        let mut letters = settings.layout.as_bytes().to_vec();
        letters.sort_unstable();
        if letters != ALPHABET.as_bytes() {
            settings.layout = ALPHABET.into();
        }
        settings
    }

    fn store(&self) -> Result<()> {
        let path = Self::path()?;
        let parent = path.parent().context("Missing shortcuts directory")?;
        std::fs::create_dir_all(parent)?;
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer(&mut temp, self)?;
        temp.as_file().sync_all()?;
        temp.persist(path)?;
        Ok(())
    }

    pub(crate) fn resolve(&self, default: &'static str) -> Option<&'static str> {
        let Some(index) = LETTERS.iter().position(|key| *key == default) else {
            return Some(default);
        };
        self.enabled
            .then(|| LETTERS[(self.layout.as_bytes()[index] - b'a') as usize])
    }

    pub(crate) fn swap(&mut self, from: char, to: char) {
        self.layout = self
            .layout
            .chars()
            .map(|letter| {
                if letter == from {
                    to
                } else if letter == to {
                    from
                } else {
                    letter
                }
            })
            .collect();
    }

    pub(crate) fn changes(&self) -> String {
        LETTERS
            .iter()
            .zip(self.layout.chars())
            .filter(|(old, new)| !old.starts_with(*new))
            .map(|(old, new)| format!("{} → {}", old.to_uppercase(), new.to_ascii_uppercase()))
            .collect::<Vec<_>>()
            .join("   ")
    }
}

/// Component bindings for input, menus and dialogs belong to GPUI. Keep them across a
/// live preference change and replace only the studio bindings layered over them.
struct Keyboard {
    components: Vec<KeyBinding>,
    preferences: LetterLayout,
    keycaps: Option<Keycaps>,
}
impl Global for Keyboard {}

pub(crate) fn initialize(cx: &mut App) {
    let components = cx.key_bindings().borrow().bindings().cloned().collect();
    cx.set_global(Keyboard {
        components,
        preferences: LetterLayout::load(),
        keycaps: None,
    });
}

pub(crate) fn current(cx: &App) -> &LetterLayout {
    &cx.global::<Keyboard>().preferences
}

pub(crate) fn change(new: LetterLayout, cx: &mut App) -> Result<()> {
    new.store()?;
    let keyboard = cx.global_mut::<Keyboard>();
    keyboard.preferences = new;
    let base = keyboard.components.clone();
    cx.clear_key_bindings();
    cx.bind_keys(base);
    crate::keymap::bind(cx);
    crate::menus::refresh(cx);
    cx.refresh_windows();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{LETTERS, LetterLayout};
    #[test]
    fn swapping_preserves_context_collisions_and_modified_shortcuts() {
        let mut p = LetterLayout::default();
        p.swap('s', 'z');
        assert_eq!(p.resolve("s"), Some("z"));
        assert_eq!(p.resolve("z"), Some("s"));
        p.swap('z', 'k');
        assert_eq!(p.resolve("s"), Some("k"));
        let mut bound = LETTERS.map(|key| p.resolve(key).unwrap());
        bound.sort();
        assert_eq!(bound, LETTERS);
        p.enabled = false;
        assert_eq!(p.resolve("s"), None);
        assert_eq!(p.resolve("alt-s"), Some("alt-s"));
        assert_eq!(p.resolve("right"), Some("right"));
    }
}

use crate::player::accessibility::{StudioControl, WindowKeys, present_sheet, status, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::{WindowExt, input::InputState};

struct KeyboardSettings {
    from: Entity<InputState>,
    to: Entity<InputState>,
    focus: FocusHandle,
    keys: WindowKeys,
    message: String,
}

pub(crate) fn open(window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| KeyboardSettings {
        from: cx.new(|cx| InputState::new(window, cx)),
        to: cx.new(|cx| InputState::new(window, cx)),
        keys: WindowKeys::default(),
        focus: cx.focus_handle(),
        message: String::new(),
    });
    let first = form.read(cx).from.focus_handle(cx);
    present_sheet("Keyboard shortcuts", form, first, window, cx);
}

impl KeyboardSettings {
    fn update_layout(&mut self, settings: LetterLayout, message: &str, cx: &mut Context<Self>) {
        self.message = match change(settings, cx) {
            Ok(()) => message.to_owned(),
            Err(error) => format!(
                "Could not save the keyboard setting. {}",
                crate::trouble::plain(&error)
            ),
        };
        cx.notify();
    }

    fn remap(&mut self, cx: &mut Context<Self>) {
        let read = |field: &Entity<InputState>| {
            let value = field.read(cx).value();
            let value = value.trim().as_bytes();
            (value.len() == 1 && value[0].is_ascii_alphabetic())
                .then(|| char::from(value[0].to_ascii_lowercase()))
        };
        let (Some(from), Some(to)) = (read(&self.from), read(&self.to)) else {
            self.message = "Enter one letter from A to Z in each field.".into();
            return cx.notify();
        };
        if from == to {
            self.message = "Choose two different letters.".into();
            return cx.notify();
        }
        let mut settings = current(cx).clone();
        settings.swap(from, to);
        self.update_layout(settings, "Letters swapped.", cx);
    }
}

impl Render for KeyboardSettings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layout = current(cx).clone();
        let changes = layout.changes();
        let button = |id: &'static str, label: &'static str, cx: &mut App| {
            self.keys
                .control(id, label, cx)
                .rounded(crate::theme::RADIUS_CONTROL)
                .px(crate::theme::CONTROL_PAD_X)
                .py(crate::theme::CONTROL_PAD_Y)
                .bg(rgb(crate::theme::CONTROL_FILL))
                .border_1()
                .border_color(rgb(crate::theme::BORDER))
                .cursor_pointer()
                .child(label)
        };
        let toggle = if layout.enabled {
            "Letter shortcuts on"
        } else {
            "Letter shortcuts off"
        };
        self.keys.embedded_frame("keyboard-settings", &self.focus, None)
            .size_full().flex().flex_col().gap(crate::theme::GAP_BLOCK)
            .p(crate::theme::WINDOW_PAD).bg(rgb(crate::theme::SURFACE)).text_color(rgb(crate::theme::TEXT))
            .child(button("letters-on", toggle, cx).studio_pressed(layout.enabled).on_click(cx.listener(|this, _, _, cx| {
                let mut layout = current(cx).clone(); layout.enabled = !layout.enabled;
                this.update_layout(layout, "Keyboard setting saved.", cx);
            })))
            .child(words("letter-help", "Switch letters off for speech input or while drawing. The menus, Tab and modified shortcuts keep working."))
            .child(crate::player::accessibility::heading("remap-heading", 2, "Swap two letter keys").text_xl().font_family(crate::theme::DISPLAY_FAMILY))
            .child(words("swap-help", "Enter the two keys you want to exchange. The swap applies in every room."))
            .child(div().flex().flex_wrap().gap(crate::theme::GAP_BLOCK)
                .child(div().min_w_0().flex_1().child("Current key").child(self.keys.field(&self.from, "Current key", cx)))
                .child(div().min_w_0().flex_1().child("New key").child(self.keys.field(&self.to, "New key", cx))))
            .child(div().flex().flex_wrap().gap(crate::theme::GAP_ROW)
                .child(button("swap-letters", "Swap keys", cx).on_click(cx.listener(|this,_,_,cx| this.remap(cx))))
                .when(!changes.is_empty(), |row| row.child(button("default-letters", "Restore default letters", cx).on_click(cx.listener(|this,_,_,cx| {
                    let mut settings = LetterLayout::default(); settings.enabled = current(cx).enabled;
                    this.update_layout(settings, "Default letters restored.", cx);
                })))))
            .when(!changes.is_empty(), |el| el.child(words("letter-changes", changes)))
            .child(words("hold-for-hints", "Hold ? in a studio room to see shortcuts on its controls."))
            .child(status("letter-status", self.message.clone()))
            .child(button("done-keys", "Done", cx).on_click(|_,window,cx| window.close_sheet(cx)))
    }
}

pub(crate) type Keycaps = std::rc::Rc<std::collections::HashMap<ElementId, SharedString>>;

pub(crate) fn keycaps(cx: &App) -> Option<Keycaps> {
    cx.try_global::<Keyboard>().and_then(|k| k.keycaps.clone())
}

pub(crate) fn show_keycaps(show: bool, cx: &mut App) {
    if keycaps(cx).is_some() == show {
        return;
    }
    let caps = show.then(|| {
        use crate::keymap::*;
        let mut labels = std::collections::HashMap::new();
        let table = configured(cx);
        let mut add = |ids: &[&'static str], action: &dyn Action| {
            if let Some(keys) = crate::menus::live_label(action, &table) {
                let label: SharedString = keys.into();
                labels.extend(ids.iter().map(|id| (ElementId::from(*id), label.clone())));
            }
        };
        add(&["room-desk"], &ShowDesk);
        add(&["room-easel"], &ShowEasel);
        add(&["room-flat-file"], &ShowFlatFile);
        add(&["room-bench"], &ShowBench);
        add(&["display-options"], &DisplayControls);
        add(&["reader"], &ReadingView);
        add(&["smaller-type"], &SmallerText);
        add(&["larger-type"], &LargerText);
        add(&["crumb-catalogue"], &AllLessons);
        add(&["record-drawing", "close-record"], &Record);
        add(&["open-sketchbook"], &OpenSketchbook);
        add(&["open-portfolio"], &OpenPortfolio);
        add(&["skill-evidence"], &OpenEvidence);
        add(&["reference-view"], &ReferenceView);
        add(&["toggle-example"], &ToggleExample);
        add(&["zoom-in"], &ZoomIn);
        add(&["zoom-out"], &ZoomOut);
        add(&["save-drawing"], &SaveDrawing);
        add(&["print-exercise"], &PrintExercise);
        add(&["print-lesson-packet"], &PrintLessonPacket);
        add(&["comparison-guides"], &ComparisonGuides);
        add(&["drawing-review"], &ReviewDrawing);
        add(&["use-this-skill"], &UseThisSkill);
        add(&["terrain-profile", "tile-preview"], &LessonTool);
        add(&["step-back"], &PreviousStage);
        add(&["independent"], &IndependentPrompt);
        add(&["reference-exercise"], &WorkedExample);
        add(&["studio-clock-pause"], &PauseClock);
        add(&["studio-clock-extend"], &ExtendClock);
        add(&["studio-clock-hide"], &ToggleClock);
        add(
            &[
                "Close",
                "Return to drawing",
                "Return to sketchbook",
                "back-to-drawing",
            ],
            &Dismiss,
        );
        add(&["Reveal check"], &CheckWork);
        add(&["Undo mark"], &UndoMark);
        add(&["Change zoom"], &ToggleZoom);
        add(&["AC is shorter"], &Predict(0));
        add(&["About equal"], &Predict(1));
        add(&["AC is longer"], &Predict(2));
        std::rc::Rc::new(labels)
    });
    cx.global_mut::<Keyboard>().keycaps = caps;
    cx.refresh_windows();
}

pub(crate) fn badge(label: SharedString) -> Div {
    crate::theme::mono(div())
        .flex_none()
        .px(crate::theme::TAG_PAD_X)
        .rounded(crate::theme::RADIUS_KEYCAP)
        .bg(rgb(crate::theme::SELECTED))
        .text_color(rgb(crate::theme::ON_SELECTED))
        .text_xs()
        .child(label)
}
