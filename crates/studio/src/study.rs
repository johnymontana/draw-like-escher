#[path = "archive.rs"]
mod archive;
#[path = "closing.rs"]
mod closing;
#[path = "evidence.rs"]
mod evidence;
#[path = "flat_file.rs"]
mod flat_file;
#[path = "attempt_labels.rs"]
mod labels;
#[path = "page_marks.rs"]
mod page_marks;
#[path = "portfolio.rs"]
mod portfolio;
#[path = "study_recall.rs"]
mod study_recall;
#[path = "suggestions.rs"]
mod suggestions;
use super::Player;
use super::accessibility::{StudioControl, group, heading, picture, status, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::input::{Input, InputEvent, InputState};
use std::{path::PathBuf, time::SystemTime};
use studio_library::{
    Attempt, Judgment, JudgmentSource, Library, Outcome, PendingSave, PracticeMode, ResumePoint,
    Uuid,
};

const FIRST_DRAWING_ACTION: &str = "Open lesson on Easel";

/// Which offered path becomes the page photo, or a plain reason why none can.
/// A drop, the file picker and the typed fallback all pass through here; the
/// library still decodes the bytes before it keeps anything.
fn accept_photo(paths: &[PathBuf]) -> Result<PathBuf, &'static str> {
    let [path] = paths else {
        return Err(if paths.is_empty() {
            "No file arrived. Drop or choose one PNG or JPEG photo of your page."
        } else {
            "Add one photo at a time. Drop or choose a single PNG or JPEG file."
        });
    };
    if !path.is_absolute() {
        return Err("Type the photo's full path, starting with /.");
    }
    let photo = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ["png", "jpg", "jpeg"].contains(&ext.to_ascii_lowercase().as_str()));
    if !photo {
        return Err("That file is not a PNG or JPEG photo. Choose a .png, .jpg or .jpeg file.");
    }
    Ok(path.clone())
}

/// What a drop onto the desk becomes: the photo for the record form, or the
/// plain reason it was refused. An interrupted save must be retried or edited first.
fn accept_drop(paths: &[PathBuf], interrupted: bool) -> Result<PathBuf, &'static str> {
    if interrupted {
        return Err("Retry or edit the interrupted drawing before adding another photo.");
    }
    accept_photo(paths)
}

fn save_receipt(page: Option<&str>, photographed: bool) -> String {
    match (page, photographed) {
        (Some(page), true) => format!("Saved notebook page {page} with its photograph."),
        (Some(page), false) => format!("Saved notebook page {page}."),
        (None, true) => "Saved your photograph.".into(),
        (None, false) => "Saved your loose sheet.".into(),
    }
}

/// The drawings shown side by side in the sketchbook, newest first in `saved`.
/// Comparison defaults to the newest drawing and First drawing to the earliest
/// drawing of the same lesson, so a lesson's only drawing is its first drawing.
fn default_pair(
    saved: &[SavedDrawing],
    left: Option<Uuid>,
    right: Option<Uuid>,
    same_lesson: impl Fn(&Attempt, &Attempt) -> bool,
) -> (Option<Uuid>, Option<Uuid>) {
    let Some(latest) = saved.first() else {
        return (left, right);
    };
    let mut right = right.or(Some(latest.attempt.id).filter(|id| Some(*id) != left));
    let mut left = left;
    if left.is_none() {
        let shown = right
            .and_then(|id| saved.iter().find(|s| s.attempt.id == id))
            .unwrap_or(latest);
        left = saved
            .iter()
            .rev()
            .find(|s| same_lesson(&s.attempt, &shown.attempt) && Some(s.attempt.id) != right)
            .map(|s| s.attempt.id);
        if left.is_none() {
            left = right.take();
        }
    }
    (left, right)
}

/// A first answer or a reassessment of an uncertain check in the sketchbook.
struct Review {
    id: Uuid,
    side: &'static str,
    source: JudgmentSource,
    previous: Judgment,
    outcome: Option<Outcome>,
    observation: Entity<InputState>,
    /// The first question's first answer takes focus when the questions open.
    first: FocusHandle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Screen {
    Capture,
    Sketchbook,
    Evidence,
    Portfolio,
}

struct Draft {
    attempt: Attempt,
    caption: Entity<InputState>,
    page: Entity<InputState>,
    /// The page after the last saved drawing, offered as the page field's placeholder and
    /// saved when nothing is typed there.
    offered_page: String,
    no_page: bool,
    photo: Entity<InputState>,
    /// The page corners chosen for the photo, once the studio has looked for its edges.
    marks: Option<page_marks::PageMarks>,
    photo_request: u64,
    /// Where the photo with its corners was last laid out, for clicks on it.
    marks_bounds: crate::canvas::CachedBounds,
    observation: Entity<InputState>,
    pending: Option<PendingSave>,
}

impl Draft {
    fn paper_page(&self, cx: &App) -> Option<String> {
        if self.no_page {
            return None;
        }
        let value = self.page.read(cx).value();
        let typed = value.trim();
        let page = if typed.is_empty() {
            &self.offered_page
        } else {
            typed
        };
        (!page.is_empty()).then(|| page.to_owned())
    }

    fn recover(pending: PendingSave, window: &mut Window, cx: &mut Context<Player>) -> Self {
        let mut field = |text: String| cx.new(|cx| InputState::new(window, cx).default_value(text));
        let attempt = pending.attempt.clone();
        Self {
            caption: field(attempt.caption.clone()),
            page: field(attempt.paper_page.clone().unwrap_or_default()),
            offered_page: String::new(),
            no_page: attempt.paper_page.is_none(),
            photo: field(
                pending
                    .photo
                    .as_ref()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ),
            observation: field(attempt.judgment.observation.clone()),
            marks: None,
            photo_request: 0,
            marks_bounds: Default::default(),
            attempt,
            pending: Some(pending),
        }
    }
}

struct SavedDrawing {
    previous_answers: Vec<Judgment>,
    attempt: Attempt,
    image: Option<PathBuf>,
    image_error: Option<String>,
}

#[derive(Default)]
pub(super) struct StudyDesk {
    pub(super) scroll: ScrollHandle,
    practice: suggestions::DeskPractice,
    pub(super) practice_open: bool,
    home_load: Option<Task<()>>,
    pub screen: Option<Screen>,
    pub(super) library: Option<Library>,
    opening: bool,
    opened_once: bool,
    /// Why the library could not open: plain words, then the full details for support.
    opening_error: Option<(String, String)>,
    pub(super) message: Option<String>,
    draft: Option<Draft>,
    pub(super) saved_page: Option<(Uuid, String)>,
    parked_drafts: std::collections::HashMap<(String, u32, String), Draft>,
    /// The page reference offered to the next drawing, read from the library.
    next_page: Option<String>,
    photo_watch: Option<Subscription>,
    /// Caption, skill and typed photo path, hidden behind "More details".
    details: bool,
    /// Self-checks shown in full: `"form"` on the record form, or a sketchbook card's side.
    open_checks: Vec<&'static str>,
    /// The close shown after a lesson's last step.
    close: closing::LessonClose,
    review: Option<Review>,
    evidence: evidence::EvidenceView,
    portfolio: portfolio::Portfolio,
    saving: bool,
    loading_history: bool,
    reload_history: bool,
    history: Vec<SavedDrawing>,
    flat: flat_file::FlatFile,
    sheet: Option<Uuid>,
    pub position_changed: bool,
    writing_position: bool,
    pending_position: Option<ResumePoint>,
}

impl Player {
    pub(super) fn finding_starting_place(&self) -> bool {
        self.desk.opening && !self.desk.opened_once
    }

    pub(super) fn open_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk.opening {
            return;
        }
        self.desk.opening = true;
        self.desk.opening_error = None;
        cx.spawn_in(window, async |this, cx| {
            let opened: anyhow::Result<_> = async {
                let library = archive::open_selected_library().await?;
                let pending = library.pending_save().await?;
                let cursor = match library.resume_point().await? {
                    Some(cursor) => Some(cursor),
                    // A library imported from another installation may have drawings but no cursor.
                    None => library.history(1).await?.into_iter().next().map(|a| ResumePoint {
                        pinup_for: None,
                        lesson_id: a.lesson_id, version: a.version, exercise_id: a.exercise_id, repetitions_done: None,
                    }),
                };
                let next_page = library.next_page().await.ok();
                let rehearsed = library.rehearsed_lessons().await?;
                let finishes = library.guided_finishes().await?;
                Ok((library, pending, cursor, next_page, rehearsed, finishes))
            }.await;
            let _ = cx.update(|window, cx| this.update(cx, |this, cx| {
                this.desk.opening = false;
                match opened {
                    Ok((library,pending,cursor,next_page,rehearsed,finishes)) => {
                        this.rehearsed_lessons = rehearsed;
                        // A saved place means an earlier session: the studio opens on the Desk.
                        let returning = cursor.is_some() && !this.desk.position_changed && !this.desk.opened_once;
                        this.desk.library = Some(library);
                        this.desk.next_page = next_page;
                        this.restore_finishes(finishes);
                        if !this.desk.position_changed && !this.desk.opened_once &&
                            let Some(cursor) = cursor && !this.restore_position(&cursor) {
                            this.desk.message = Some("The step you stopped at is no longer in this lesson, so it starts from the beginning. Your drawings are still in your sketchbook.".into());
                        }
                        this.desk.opened_once = true;
                        if this.desk.position_changed { this.checkpoint(cx); }
                        if let Some(pending) = pending {
                            let photo = pending.photo.clone();
                            this.desk.draft = Some(Draft::recover(pending, window, cx));
                            if let Some(path) = photo { this.examine_photo(path,cx); }
                            this.watch_typed_photo(cx);
                            this.show_screen(Screen::Capture);
                            this.restore_focus = Some(this.presentation.keys.handle("save-drawing",cx));
                            this.desk.message = Some("An earlier save was interrupted. Retry this drawing or edit the draft.".into());
                            this.browser = None;
                            this.quiet = false;
                        }
                        if returning { this.open_on_desk(); }
                        if this.closing() { this.load_close(cx); }
                        if this.rooms.room == super::shell::Room::Desk { this.refresh_home(cx); }
                        if this.browser.is_some() { this.load_catalogue_progress(cx); }
                        if this.desk.screen == Some(Screen::Sketchbook) { this.load_history(cx); }
                        if this.desk.screen == Some(Screen::Evidence) { this.open_evidence(cx); }
                        if this.desk.screen==Some(Screen::Portfolio) {this.open_portfolio(cx);}
                    }
                    Err(error) => {
                        this.desk.opening_error =
                            Some((crate::trouble::plain(&error), crate::trouble::details(&error)))
                    }
                }
                if this.desk.screen == Some(Screen::Capture) && this.desk.draft.is_none() {
                    this.open_capture(window, cx);
                }
                cx.notify();
            }));
        }).detach();
        cx.notify();
    }

    /// Moves the desk to another screen. A status message belongs to the
    /// screen that showed it, so it never follows the learner elsewhere.
    pub(super) fn show_screen(&mut self, screen: Screen) {
        if self.desk.screen != Some(screen) {
            self.desk.message = None;
        }
        self.desk.screen = Some(screen);
        self.enter_screen(screen);
    }

    pub(super) fn capture_subject(&self) -> Option<&str> {
        let draft = self.desk.draft.as_ref()?;
        Some(
            self.lesson_title(&draft.attempt.lesson_id)
                .unwrap_or(&draft.attempt.caption),
        )
    }

    fn lesson_title(&self, lesson_id: &str) -> Option<&str> {
        self.pack
            .lesson(lesson_id)
            .map(|lesson| lesson.title.as_str())
    }

    /// "The shape inside a handle, 2nd attempt · p. 4 · Tuesday", numbered among
    /// the saved drawings of the same lesson.
    pub(super) fn attempt_title(&self, a: &Attempt) -> String {
        let subject = self
            .lesson_title(&a.lesson_id)
            .map(str::to_owned)
            .unwrap_or_else(|| labels::subject_from_id(&a.lesson_id));
        let number = labels::attempt_number(self.desk.history.iter().map(|d| &d.attempt), a);
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        labels::title(
            &subject,
            number,
            a.paper_page.as_deref(),
            a.captured_at_ms,
            now,
        )
    }

    fn position(&self) -> ResumePoint {
        let lesson = self.lesson();
        ResumePoint {
            pinup_for: self.closing().then(|| lesson.transfer.id.clone()),
            repetitions_done: self.drill_target().map(|_| self.drill_count()),
            lesson_id: lesson.id.clone(),
            version: lesson.version,
            exercise_id: lesson
                .steps
                .get(self.stage)
                .map(|s| &s.id)
                .unwrap_or(&lesson.transfer.id)
                .clone(),
        }
    }

    fn restore_position(&mut self, cursor: &ResumePoint) -> bool {
        // The saved version does not choose the lesson: a lesson that only gained pictures or
        // new wording still has the step (content/schema/README.md, "Saved work").
        let Some(index) = self
            .pack
            .lessons
            .iter()
            .position(|lesson| lesson.id == cursor.lesson_id)
        else {
            return false;
        };
        let Some(stage) = self.pack.lessons[index].stage_of(&cursor.exercise_id) else {
            return false;
        };
        self.lesson = index;
        self.go_to(stage);
        self.restore_pinup(cursor);
        // Historical drawing links carry no tally. Reopening one keeps the current practice set.
        if let Some(count) = cursor.repetitions_done {
            self.set_drill_count(count);
        }
        true
    }

    pub(super) fn checkpoint(&mut self, cx: &mut Context<Self>) {
        self.desk.position_changed = true;
        self.desk.pending_position = Some(self.position());
        self.write_position(cx);
    }

    fn write_position(&mut self, cx: &mut Context<Self>) {
        if self.desk.writing_position {
            return;
        }
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let Some(cursor) = self.desk.pending_position.take() else {
            return;
        };
        self.desk.writing_position = true;
        cx.spawn(async move |this, cx| {
            let result = library.checkpoint(cursor.clone()).await;
            let _ = this.update(cx, |this, cx| {
                this.desk.writing_position = false;
                if let Err(error) = result {
                    this.desk.message = Some(format!(
                        "Could not save your place. {}",
                        crate::trouble::plain(&error)
                    ));
                    if this.desk.pending_position.is_none() {
                        this.desk.pending_position = Some(cursor);
                        cx.notify();
                        return;
                    }
                }
                this.write_position(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn open_capture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk.screen.is_none() {
            // Focus goes back to the control that opened the form. The tray closes as Record
            // runs from it, giving focus to its toggle first.
            self.presentation.desk_origin = window.focused(cx).filter(|f| *f != self.focus);
        }
        self.browser = None;
        let position = self.position();
        let key = (position.lesson_id, position.version, position.exercise_id);
        // An interrupted save always owns the form until it is acknowledged. Ordinary
        // drafts stay with the exact lesson step while the learner works elsewhere.
        if let Some(draft) = &self.desk.draft {
            let a = &draft.attempt;
            let old_key = (a.lesson_id.clone(), a.version, a.exercise_id.clone());
            if draft.pending.is_none()
                && old_key != key
                && let Some(draft) = self.desk.draft.take()
            {
                self.desk.parked_drafts.insert(old_key, draft);
            }
        }
        if self.desk.draft.is_none() {
            self.desk.draft = self.desk.parked_drafts.remove(&key);
        }
        if self.desk.draft.is_none() && !self.desk.opening {
            self.desk.message = None;
            let lesson = self.lesson();
            let step = lesson.steps.get(self.stage);
            let criterion = step
                .and_then(|s| s.criterion.as_deref())
                .and_then(|id| lesson.criterion(id))
                .unwrap_or_else(|| {
                    if step.is_none() {
                        lesson.criterion(&lesson.transfer.criterion).unwrap()
                    } else {
                        &lesson.criteria[0]
                    }
                });
            // The sketchbook titles each drawing from its lesson, attempt, page and
            // day; the stored caption stays plain for print and the coach window. The
            // lesson title is the caption's placeholder, saved when nothing is typed, so a
            // typed caption replaces it rather than running on from it.
            let caption =
                cx.new(|cx| InputState::new(window, cx).placeholder(lesson.title.clone()));
            // The page after the last saved drawing is the page field's placeholder in the same
            // way, so typing a page number replaces the offered one.
            let offered_page = self.desk.next_page.clone().unwrap_or_default();
            let page = cx.new(|cx| InputState::new(window, cx).placeholder(offered_page.clone()));
            let mut field = |text: String, cx: &mut Context<Self>| {
                cx.new(|cx| {
                    let mut input = InputState::new(window, cx);
                    input.set_value(text, window, cx);
                    input
                })
            };
            self.desk.draft = Some(Draft {
                attempt: Attempt {
                    practice_only: Some(step.is_some_and(|step| {
                        crate::saved_work::rehearsal(self.pack.format_version, &step.kind)
                    })),
                    id: Uuid::new_v4(),
                    captured_at_ms: SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as i64,
                    lesson_id: lesson.id.clone(),
                    version: lesson.version,
                    exercise_id: self.position().exercise_id,
                    criterion_id: criterion.id.clone(),
                    criterion_prompt: criterion.prompt.clone(),
                    skill_id: criterion.skill.clone(),
                    mode: if step.is_some() {
                        PracticeMode::Guided
                    } else {
                        PracticeMode::Independent
                    },
                    caption: String::new(),
                    paper_page: None,
                    project_id: evidence::project_for_lesson(lesson),
                    media: None,
                    judgment: Judgment {
                        source: JudgmentSource::SelfReview,
                        outcome: Outcome::Unreviewed,
                        observation: String::new(),
                    },
                },
                caption,
                page,
                offered_page,
                no_page: false,
                photo: field(String::new(), cx),
                marks: None,
                photo_request: 0,
                marks_bounds: Default::default(),
                observation: field(String::new(), cx),
                pending: None,
            });
        }
        self.watch_typed_photo(cx);
        if let Some(draft) = &self.desk.draft
            && draft.pending.is_none()
            && draft.marks.is_none()
            && let Ok(path) = accept_photo(&[PathBuf::from(draft.photo.read(cx).value().trim())])
        {
            self.examine_photo(path, cx);
        }
        self.show_screen(Screen::Capture);
        // The form's title counts the drawings already saved from this lesson.
        self.load_history(cx);
        self.desk.details = false;
        self.desk.scroll.set_offset(Default::default());
        if let Some(draft) = &self.desk.draft
            && draft.pending.is_none()
        {
            draft.page.read(cx).focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }

    pub(super) fn open_sketchbook(&mut self, cx: &mut Context<Self>) {
        self.open_drawers(None, cx);
    }

    fn open_drawers(&mut self, selected: Option<Uuid>, cx: &mut Context<Self>) {
        if self.desk.screen.is_none() {
            self.presentation.desk_origin = self.presentation.keys.opener(&self.focus);
        }
        self.refocus = true;
        self.browser = None;
        self.show_screen(Screen::Sketchbook);
        self.desk.flat.inspecting = selected.is_some();
        self.desk.flat.focus_sheet = selected.is_some();
        self.desk.flat.tools_open = false;
        self.desk.flat.recall = None;
        self.desk.flat.choosing_partner = false;
        self.desk.flat.reset_find();
        self.desk.sheet = selected;
        self.desk.review = None;
        self.load_history(cx);
        cx.notify();
    }

    pub(super) fn leave_desk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.desk.screen = None;
        self.rooms.room = super::shell::Room::Easel;
        self.desk.message = None;
        // A drawing saved from the lesson close appears there on return.
        if self.closing() {
            self.load_close(cx);
        }
        self.presentation
            .desk_origin
            .take()
            .unwrap_or_else(|| self.focus.clone())
            .focus(window, cx);
        cx.notify();
    }

    fn load_history(&mut self, cx: &mut Context<Self>) {
        if self.desk.loading_history {
            self.desk.reload_history = true;
            return;
        }
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        self.desk.loading_history = true;
        // Grid rows request thumbnails as they appear. Only open sheets and the
        // printable portfolio need full-size originals or straightened copies.
        let portfolio = self.desk.screen == Some(Screen::Portfolio);
        let selected = self.desk.sheet.filter(|_| self.desk.flat.inspecting);
        cx.spawn(async move |this, cx| {
            let result: anyhow::Result<Vec<SavedDrawing>> = async {
                let mut saved = vec![];
                for attempt in library.portfolio().await? {
                    let (image, image_error) = match attempt
                        .media
                        .clone()
                        .filter(|_| portfolio || selected == Some(attempt.id))
                    {
                        Some(media) => {
                            match library.drawing_display_path(attempt.id, media).await {
                                Ok(path) => (Some(path), None),
                                Err(err) => (None, Some(crate::trouble::plain(&err))),
                            }
                        }
                        None => (None, None),
                    };
                    let previous_answers = if selected == Some(attempt.id) {
                        library.previous_answers(attempt.id).await?
                    } else {
                        Vec::new()
                    };
                    saved.push(SavedDrawing {
                        previous_answers,
                        attempt,
                        image,
                        image_error,
                    });
                }
                Ok(saved)
            }
            .await;
            let _ = this.update(cx, |this, cx| {
                this.desk.loading_history = false;
                match result {
                    Ok(saved) => {
                        this.desk.history = saved;
                        this.index_drawers();
                        if this.desk.screen == Some(Screen::Sketchbook)
                            && this.desk.flat.inspecting
                            && selected == this.desk.sheet
                            && this.desk.review.is_none()
                            && this.desk.flat.focus_sheet
                        {
                            this.desk.flat.focus_sheet = false;
                            this.restore_focus =
                                Some(this.presentation.keys.handle("flat-back", cx));
                        }
                    }
                    Err(e) => {
                        this.desk.message = Some(format!(
                            "Could not load your drawings. {}",
                            crate::trouble::plain(&e)
                        ))
                    }
                }
                if std::mem::take(&mut this.desk.reload_history) {
                    this.load_history(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn choose_photo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk.draft.is_none() {
            return;
        }
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Add photo".into()),
        });
        cx.spawn_in(window,async move|this,cx|{
            match paths.await {
                Ok(Ok(Some(paths)))=>{
                    let _=cx.update(|window,cx|this.update(cx,|this,cx|this.offer_photo(&paths,window,cx)));
                },
                Ok(Ok(None))=>{},
                _=>{ let _=this.update(cx,|this,cx|{this.desk.message=Some("The file picker could not open. Open More details and type the photo's full path.".into());cx.notify()}); }
            }
        }).detach();
    }

    /// A file dropped anywhere on the desk or the form becomes the page photo of a draft.
    /// A refused drop says why on whichever screen received it, draft or not.
    fn drop_photo(&mut self, paths: &ExternalPaths, window: &mut Window, cx: &mut Context<Self>) {
        let interrupted = self
            .desk
            .draft
            .as_ref()
            .is_some_and(|d| d.pending.is_some());
        if let Err(reason) = accept_drop(paths.paths(), interrupted) {
            self.desk.message = Some(reason.into());
            return cx.notify();
        }
        if self.desk.screen != Some(Screen::Capture) {
            self.open_capture(window, cx);
        }
        self.offer_photo(paths.paths(), window, cx);
    }

    fn watch_typed_photo(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = &self.desk.draft else {
            return;
        };
        self.desk.photo_watch = Some(cx.subscribe(
            &draft.photo,
            |this, field, event: &InputEvent, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                let Some(draft) = this.desk.draft.as_mut().filter(|d| d.pending.is_none()) else {
                    return;
                };
                let path = PathBuf::from(field.read(cx).value().trim());
                if let Ok(path) = accept_photo(&[path]) {
                    this.examine_photo(path, cx);
                } else {
                    draft.photo_request = draft.photo_request.wrapping_add(1);
                    draft.marks = None;
                    cx.notify();
                }
            },
        ));
    }

    fn offer_photo(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.desk.draft.as_ref().filter(|d| d.pending.is_none()) else {
            // The form is not ready, for example while the library is still opening.
            if self.desk.message.is_none() {
                self.desk.message = Some(
                    "The record form is not open yet. Add the photo again in a moment.".into(),
                );
            }
            return cx.notify();
        };
        match accept_photo(paths) {
            Ok(path) => {
                draft.photo.update(cx, |input, cx| {
                    input.set_value(path.to_string_lossy().into_owned(), window, cx)
                });
                self.desk.message = None;
                self.examine_photo(path, cx);
            }
            Err(reason) => self.desk.message = Some(reason.into()),
        }
        cx.notify();
    }

    /// Look for the page's edges in a chosen photo, away from the window's thread. A photo
    /// that cannot be read gets no corners; saving reports why.
    fn examine_photo(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let Some(draft) = self.desk.draft.as_mut() else {
            return;
        };
        draft.marks = None;
        draft.photo_request = draft.photo_request.wrapping_add(1);
        let request = (draft.attempt.id, draft.photo_request);
        let examined = cx.background_spawn({
            let path = path.clone();
            async move { studio_library::straighten::examine_for_capture(&path) }
        });
        cx.spawn(async move |this, cx| {
            let examined = examined.await;
            let _ = this.update(cx, |this, cx| {
                let Some(draft) = this.desk.draft.as_mut() else {
                    return;
                };
                if (draft.attempt.id, draft.photo_request) != request {
                    return;
                }
                // The learner may have chosen another photo meanwhile.
                if draft.photo.read(cx).value().trim() != path.to_string_lossy() {
                    return;
                }
                draft.marks = examined.ok().map(|(examined, preview)| {
                    let mut marks = page_marks::PageMarks::new(path, examined);
                    marks.preview = preview.map(|bytes| {
                        std::sync::Arc::new(Image::from_bytes(ImageFormat::Png, bytes))
                    });
                    marks
                });
                cx.notify();
            });
        })
        .detach();
    }

    /// Change the corners chosen for the draft's photo.
    fn change_marks(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut page_marks::PageMarks),
    ) {
        if let Some(marks) = self
            .desk
            .draft
            .as_mut()
            .filter(|d| d.pending.is_none())
            .and_then(|d| d.marks.as_mut())
        {
            change(marks);
            cx.notify();
        }
    }

    pub(super) fn save_drawing(&mut self, cx: &mut Context<Self>) {
        if self.desk.saving {
            return;
        }
        let Some(library) = self.desk.library.clone() else {
            self.desk.message = Some(
                "Open the local library to save this drawing. Your draft is still here.".into(),
            );
            cx.notify();
            return;
        };
        // An empty caption field saves its placeholder, the lesson title.
        let default_caption = self
            .desk
            .draft
            .as_ref()
            .and_then(|draft| self.lesson_title(&draft.attempt.lesson_id))
            .unwrap_or_default()
            .to_owned();
        let Some(draft) = self.desk.draft.as_mut() else {
            return;
        };
        if draft.pending.is_none() {
            let get = |field: &Entity<InputState>| field.read(cx).value().trim().to_owned();
            let mut attempt = draft.attempt.clone();
            attempt.caption = get(&draft.caption);
            if attempt.caption.is_empty() {
                attempt.caption = default_caption;
            }
            // An empty page field saves its placeholder, the offered page.
            let page = draft.paper_page(cx);
            let photo = get(&draft.photo);
            if page.is_none() && photo.is_empty() && !draft.no_page {
                self.desk.message = Some(
                    "Enter a notebook page, select No notebook page, or choose a photo.".into(),
                );
                cx.notify();
                return;
            }
            if !photo.is_empty()
                && let Err(reason) = accept_photo(&[PathBuf::from(&photo)])
            {
                self.desk.message = Some(reason.into());
                cx.notify();
                return;
            }
            // Corners chosen for another photo, such as one replaced by a typed path, are not
            // this photo's.
            let marks = draft
                .marks
                .as_ref()
                .filter(|marks| marks.is_for(std::path::Path::new(&photo)));
            if let Some(problem) = marks.and_then(|marks| marks.problem()) {
                self.desk.message = Some(problem.into());
                cx.notify();
                return;
            }
            let page_corners = marks.and_then(|marks| marks.to_save());
            attempt.paper_page = page;
            attempt.judgment.observation = get(&draft.observation);
            if attempt.judgment.outcome == Outcome::Observed
                && attempt.judgment.observation.is_empty()
            {
                self.desk.message = Some("Describe what you observed for this check.".into());
                cx.notify();
                return;
            }
            draft.pending = Some(PendingSave {
                attempt,
                photo: (!photo.is_empty()).then(|| PathBuf::from(photo)),
                page_corners,
            });
        }
        let pending = draft.pending.clone().unwrap();
        let receipt = save_receipt(
            pending.attempt.paper_page.as_deref(),
            pending.photo.is_some(),
        );
        let id = pending.attempt.id;
        let page_corners = pending.page_corners;
        self.desk.saving = true;
        self.desk.message = None;
        cx.spawn(async move |this, cx| {
            let saved: anyhow::Result<Uuid> = async {
                library.prepare_save(pending.clone()).await?;
                let id = match pending.photo {
                    Some(path) => {
                        library
                            .import_framed(pending.attempt, path, page_corners)
                            .await?
                    }
                    None => library.save(pending.attempt).await?,
                };
                library.clear_pending(id).await?;
                Ok(id)
            }
            .await;
            let next_page = library.next_page().await.ok();
            let _ = this.update(cx, |this, cx| {
                this.desk.saving = false;
                if next_page.is_some() {
                    this.desk.next_page = next_page;
                }
                match saved {
                    Ok(id) => {
                        this.show_saved(id, receipt, cx);
                    }
                    Err(e) => {
                        this.capture_message(
                            id,
                            format!(
                                "Drawing could not be confirmed. Retry the same drawing. {}",
                                crate::trouble::plain(&e)
                            ),
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn capture_message(&mut self, id: Uuid, message: String) {
        if self.desk.screen == Some(Screen::Capture)
            && self
                .desk
                .draft
                .as_ref()
                .is_some_and(|draft| draft.attempt.id == id)
        {
            self.desk.message = Some(message);
        }
    }

    fn show_saved(&mut self, id: Uuid, receipt: String, cx: &mut Context<Self>) {
        if let Some(library) = self.desk.library.clone() {
            cx.spawn(async move |this, cx| {
                let result = library.rehearsed_lessons().await;
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(lessons) => this.rehearsed_lessons = lessons,
                        Err(err) => this.tool_error = Some(crate::trouble::plain(&err)),
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        let same_draft = self.desk.draft.as_ref().is_some_and(|d| d.attempt.id == id);
        if same_draft {
            self.desk.draft = None;
            self.desk.photo_watch = None;
        }
        // A photo import may finish after the learner has navigated elsewhere.
        if same_draft && self.desk.screen == Some(Screen::Capture) {
            self.desk.screen = None;
            self.desk.message = None;
            self.presentation.desk_origin = None;
            self.refocus = true;
            self.desk.saved_page = Some((id, receipt));
            self.scroll.set_offset(Default::default());
            if self.closing() {
                self.load_close(cx);
            }
        } else if self.rooms.room == super::shell::Room::Desk {
            self.refresh_home(cx);
        } else if matches!(
            self.desk.screen,
            Some(Screen::Sketchbook | Screen::Portfolio)
        ) {
            self.load_history(cx);
        }
    }

    pub(super) fn saved_page_notice(&self, cx: &mut Context<Self>) -> Option<Div> {
        let (id, message) = self.desk.saved_page.as_ref()?;
        let id = *id;
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(crate::theme::GAP_ROW)
                .px(crate::theme::GUTTER_COMPACT)
                .child(status("saved-page-status", message.clone()))
                .child(
                    self.link("view-saved-page", "View saved page")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.show_flat_sheet(id, cx);
                            this.desk.flat.from_receipt = true;
                        })),
                ),
        )
    }

    fn keep_review(&mut self, cx: &mut Context<Self>) {
        if self.desk.saving {
            return;
        }
        let (Some(library), Some(review)) = (self.desk.library.clone(), &self.desk.review) else {
            return;
        };
        let Some(outcome) = review.outcome.clone() else {
            self.desk.message = Some("Choose what the check found.".into());
            cx.notify();
            return;
        };
        let observation = review.observation.read(cx).value().trim().to_owned();
        if outcome == Outcome::Observed && observation.is_empty() {
            self.desk.message = Some("Describe what you observed for this check.".into());
            cx.notify();
            return;
        }
        let id = review.id;
        let previous = review.previous.clone();
        let judgment = Judgment {
            source: review.source.clone(),
            outcome,
            observation,
        };
        self.desk.saving = true;
        cx.spawn(async move |this, cx| {
            let reviewed = if previous.outcome == Outcome::Uncertain {
                library
                    .reassess_judgment(id, previous.clone(), judgment)
                    .await
            } else {
                library.review_judgment(id, judgment).await
            };
            let _ = this.update(cx, |this, cx| {
                this.desk.saving = false;
                match reviewed {
                    Ok(attempt) => {
                        if let Some(saved) =
                            this.desk.history.iter_mut().find(|d| d.attempt.id == id)
                        {
                            if previous.outcome != Outcome::Unreviewed
                                || !previous.observation.is_empty()
                            {
                                saved.previous_answers.push(previous);
                            }
                            saved.attempt = attempt;
                        }
                        this.desk.review = None;
                        this.refocus = true;
                        this.desk.message = Some("Check answered.".into());
                    }
                    Err(e) => {
                        this.desk.message = Some(format!(
                            "Could not keep this answer. {}",
                            crate::trouble::plain(&e)
                        ))
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn refresh_next_page(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            if let Ok(page) = library.next_page().await {
                let _ = this.update(cx, |this, _| this.desk.next_page = Some(page));
            }
        })
        .detach();
    }

    fn edit_failed_save(&mut self, cx: &mut Context<Self>) {
        if self.desk.saving {
            return;
        }
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let Some(draft) = &self.desk.draft else {
            return;
        };
        let id = draft.attempt.id;
        self.desk.saving = true;
        cx.spawn(async move |this, cx| {
            let checked: anyhow::Result<Option<Attempt>> = async {
                let committed = library.attempt(id).await?;
                library.clear_pending(id).await?;
                Ok(committed)
            }
            .await;
            let _ = this.update(cx, |this, cx| {
                this.desk.saving = false;
                match checked {
                    Ok(Some(attempt)) => {
                        this.show_saved(
                            id,
                            save_receipt(attempt.paper_page.as_deref(), attempt.media.is_some()),
                            cx,
                        );
                        this.refresh_next_page(cx);
                    }
                    Ok(None) => {
                        if let Some(draft) = &mut this.desk.draft
                            && draft.attempt.id == id
                        {
                            draft.pending = None;
                        }
                        this.capture_message(id, "Edit your draft and save when ready.".into());
                    }
                    Err(error) => this.capture_message(
                        id,
                        format!(
                            "Could not verify this save. {}",
                            crate::trouble::plain(&error)
                        ),
                    ),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// A desk button.
    fn link(&self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
        self.desk_button(id, label, false)
    }

    /// A desk control that shows whether it is the chosen one of its group, and says so as a
    /// radio button.
    fn choice(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selected: bool,
    ) -> Stateful<Div> {
        self.desk_button(id, label, selected)
            .studio_choice(selected)
    }

    fn desk_button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selected: bool,
    ) -> Stateful<Div> {
        let label: SharedString = label.into();
        self.presentation
            .keys
            .control(id, label.clone())
            .cursor_pointer()
            .rounded(crate::theme::RADIUS_CONTROL)
            .border_1()
            .border_color(rgb(crate::theme::BORDER))
            .px(crate::theme::CONTROL_PAD_X)
            .py(crate::theme::CONTROL_PAD_Y)
            .text_sm()
            .bg(rgb(crate::theme::CONTROL_FILL))
            .text_color(rgb(crate::theme::ON_CONTROL))
            .map(|e| match selected {
                true => e.studio_selected(),
                false => e.hover(|e| e.bg(rgb(crate::theme::HOVER_DESK_CONTROL))),
            })
            .child(label)
    }

    /// The title of skill `id` from the lesson pack, or the slug in plain words.
    pub(super) fn skill_title(&self, id: &str) -> String {
        match self.pack.skills.iter().find(|skill| skill.id == id) {
            Some(skill) => skill.title.clone(),
            None => {
                let words = id.replace('-', " ");
                let mut chars = words.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect())
                    .unwrap_or_default()
            }
        }
    }

    pub(super) fn criterion_title(&self, check: &studio_curriculum::Criterion) -> String {
        check
            .label
            .clone()
            .unwrap_or_else(|| self.skill_title(&check.skill))
    }

    /// A self-check named by its skill or authored label, as on the lesson's card. Choosing the name shows the
    /// full question under it, and choosing it again hides the question. `key` names the place.
    /// While the check on a sketchbook card is being answered, its question stays in view.
    fn check_disclosure(
        &self,
        key: &'static str,
        attempt: &Attempt,
        cx: &mut Context<Self>,
    ) -> Div {
        let title = crate::saved_work::lesson_of(&self.pack, attempt)
            .and_then(|lesson| lesson.criterion(&attempt.criterion_id))
            .map(|c| self.criterion_title(c))
            .unwrap_or_else(|| self.skill_title(&attempt.skill_id));
        let open = self.desk.open_checks.contains(&key)
            || self
                .desk
                .review
                .as_ref()
                .is_some_and(|review| review.side == key);
        div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .child(
                div().flex().child(
                    self.link(
                        SharedString::from(format!("self-check-{key}")),
                        format!("Self-check · {title}"),
                    )
                    .aria_expanded(open)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let checks = &mut this.desk.open_checks;
                        match checks.iter().position(|&k| k == key) {
                            Some(at) => drop(checks.remove(at)),
                            None => checks.push(key),
                        }
                        cx.notify();
                    })),
                ),
            )
            .when(open, |el| {
                el.child(
                    div()
                        .w_full()
                        .border_l_2()
                        .border_color(rgb(crate::theme::ACCENT))
                        .pl(crate::theme::INDENT)
                        .child(words(
                            SharedString::from(format!("check-question-{key}")),
                            attempt.criterion_prompt.clone(),
                        )),
                )
            })
    }

    fn capture_form(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let draft = self.desk.draft.as_ref().unwrap();
        let frozen = draft.pending.is_some();
        // A recovered save shows everything it will retry; a new one shows two fields.
        let details = self.desk.details || frozen;
        let field = |label: &'static str, input: &Entity<InputState>| {
            div()
                .flex()
                .flex_col()
                .gap(crate::theme::GAP_TIGHT)
                .child(div().text_sm().child(label))
                .child(
                    Input::new(input)
                        .aria_label(if frozen {
                            format!("{label}, read only")
                        } else {
                            label.to_owned()
                        })
                        .readonly(frozen)
                        .when(frozen, |field| {
                            field
                                .bg(rgb(crate::theme::FROZEN_FIELD_FILL))
                                .text_color(rgb(crate::theme::FROZEN_FIELD_TEXT))
                                .border_color(rgb(crate::theme::INPUT_EDGE))
                        })
                        .px(px(crate::theme::INPUT_INSET)),
                )
        };
        // The title this drawing will carry in the sketchbook, with the page as typed or, with
        // nothing typed, the offered page.
        let mut titled = draft.attempt.clone();
        titled.paper_page = draft.paper_page(cx);
        let choose_panel =
            titled.lesson_id == "atlas-block" && !frozen && titled.practice_only != Some(true);
        let practice_only = titled.practice_only.unwrap_or_else(|| {
            studio_library::suggestions::NotEvidence::classifies(
                &titled,
                &crate::saved_work::practice_only(&self.pack),
            )
        });
        div()
            .id("record-form")
            .role(Role::Form)
            .aria_label("Record your drawing")
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(crate::theme::LEARNER))
                    .child(words("draft-title", self.attempt_title(&titled))),
            )
            .when(practice_only, |el| el.child(words("practice-only-drawing", "Practice drawing · This study stays in your sketchbook and is kept out of skill evidence.")))
            .when(!draft.no_page, |el| {
                el.child(field("Notebook page", &draft.page))
            })
            .when(!frozen, |el| {
                el.child(
                    self.desk_button("no-notebook-page", "No notebook page", draft.no_page)
                        .self_start()
                        .role(Role::CheckBox)
                        .aria_toggled(draft.no_page.into())
                        .when(draft.no_page, |button| button.child(" ✓"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(draft) = this.desk.draft.as_mut() {
                                draft.no_page = !draft.no_page;
                            }
                            cx.notify();
                        })),
                )
            })
            .when(frozen && draft.no_page, |el| {
                el.child(words("saved-no-page", "No notebook page"))
            })
            .when(choose_panel, |el| el.child(self.criterion_choices(draft, cx)))
            .child(self.check_disclosure(
                "form",
                &draft.attempt,
                cx,
            ))
            .child(field(
                "One thing you noticed (optional)",
                &draft.observation,
            ))
            .child(self.photo_row(draft, cx))
            .when(!frozen, |el| {
                el.child(
                    div().flex().child(
                        self.link(
                            "more-details",
                            if details {
                                "Fewer details"
                            } else if choose_panel {
                                "More details: caption, typed path"
                            } else {
                                "More details: caption, skill, typed path"
                            },
                        )
                        .aria_expanded(details)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.desk.details = !this.desk.details;
                            cx.notify();
                        })),
                    ),
                )
            })
            .when(details, |el| {
                el.child(field("Caption", &draft.caption))
                    .when(!choose_panel, |el| el.child(self.criterion_choices(draft, cx)))
                    .child(field(
                        "Or type the photo's full path (advanced)",
                        &draft.photo,
                    ))
            })
            .child(div().text_sm().child(words(
                "check-later",
                "Answer the check later, from the drawing in your sketchbook.",
            )))
            .child(
                div()
                    .flex()
                    .items_start()
                    .flex_wrap()
                    .gap(crate::theme::GAP_ROW)
                    .when(!self.desk.saving, |row| {
                        row.child(
                            // The form's one primary action.
                            self.presentation
                                .keys
                                .control(
                                    "save-drawing",
                                    if frozen { "Retry save" } else { "Save drawing" },
                                )
                                .cursor_pointer()
                                .rounded(crate::theme::RADIUS_CONTROL)
                                .border_1()
                                .border_color(rgb(crate::theme::PRIMARY))
                                .px(crate::theme::CONTROL_PAD_X)
                                .py(crate::theme::CONTROL_PAD_Y)
                                .text_sm()
                                .bg(rgb(crate::theme::PRIMARY))
                                .text_color(rgb(crate::theme::ON_PRIMARY))
                                .hover(|e| e.bg(rgb(crate::theme::PRIMARY_HOVER)))
                                .child(if frozen { "Retry save" } else { "Save drawing" })
                                .on_click(cx.listener(|this, _, _, cx| this.save_drawing(cx))),
                        )
                    })
                    .when(self.desk.saving, |row| {
                        row.child(words("saving", "Saving drawing…"))
                    })
                    .when(frozen && !self.desk.saving, |row| {
                        row.child(
                            self.link("edit-draft", "Edit draft")
                                .on_click(cx.listener(|this, _, _, cx| this.edit_failed_save(cx))),
                        )
                    })
                    .when(!frozen && !self.desk.saving, |row| {
                        row.child(self.link("discard-draft", "Discard draft").on_click(
                            cx.listener(|this, _, win, cx| {
                                this.desk.draft = None;
                                this.desk.message = None;
                                this.leave_desk(win, cx);
                            }),
                        ))
                    }),
            )
    }

    /// The page photo: a drop zone and the file picker, or the chosen photo.
    fn photo_row(&self, draft: &Draft, cx: &mut Context<Self>) -> Div {
        let frozen = draft.pending.is_some();
        let value = draft.photo.read(cx).value().trim().to_owned();
        let choose = |label: &'static str| {
            self.link("choose-photo", label)
                .on_click(cx.listener(|this, _, win, cx| this.choose_photo(win, cx)))
        };
        let row = div().flex().flex_col().gap(crate::theme::GAP_ROW).child(
            div()
                .text_sm()
                .child(words("photo-label", "Page photo (optional)")),
        );
        // A half-typed fallback path is not a photo yet: keep offering the picker.
        if accept_photo(&[PathBuf::from(&value)]).is_err() {
            if frozen {
                return row.child(div().text_sm().child(words("no-photo", "No photo")));
            }
            return row.child(
                div()
                    .id("photo-drop")
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(crate::theme::GAP_BLOCK)
                    .p(crate::theme::CARD_PAD)
                    .border_1()
                    .border_dashed()
                    .border_color(rgb(crate::theme::BORDER))
                    .rounded(crate::theme::RADIUS_CARD)
                    .drag_over::<ExternalPaths>(|style, _, _, _| {
                        style
                            .bg(rgb(crate::theme::FOCUS_FILL))
                            .border_color(rgb(crate::theme::FOCUS_RING))
                    })
                    .child(choose("Choose photo…"))
                    .child(words(
                        "drop-hint",
                        "or drop a PNG or JPEG of your page here",
                    )),
            );
        }
        let path = PathBuf::from(&value);
        let marks = draft
            .marks
            .as_ref()
            .filter(|marks| path.is_file() && marks.is_for(&path));
        row.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(crate::theme::GAP_BLOCK)
                .when_some(marks.filter(|_| frozen), |el, marks| {
                    let source = marks
                        .preview
                        .clone()
                        .map(ImageSource::from)
                        .unwrap_or_else(|| path.clone().into());
                    el.child(
                        picture("draft-photo", "Photo of your page")
                            .relative()
                            .w(px(160.))
                            .h(px(120.))
                            .child(
                                img(source)
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full()
                                    .object_fit(ObjectFit::Contain),
                            ),
                    )
                })
                .child(div().child(words(
                    "photo-state",
                    if path.is_file() {
                        "Page photo added"
                    } else {
                        "The photo is not there yet. Choose it again or drop it here."
                    },
                )))
                .when(!frozen, |el| {
                    el.child(choose("Choose another…")).child(
                        self.link("remove-photo", "Remove photo")
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(draft) = &mut this.desk.draft {
                                    draft
                                        .photo
                                        .update(cx, |input, cx| input.set_value("", window, cx));
                                    draft.marks = None;
                                }
                                cx.notify();
                            })),
                    )
                }),
        )
        .when_some(marks.filter(|_| !frozen), |el, marks| {
            el.child(self.page_marks_panel(marks, path.clone(), draft, cx))
        })
    }

    /// The photo with its page outlined, and the choice of what saving does with it:
    /// straighten it to the edges found or to corners the learner marks, or keep it as taken.
    /// Every corner can be placed with the Move buttons as well as by clicking the photo.
    fn page_marks_panel(
        &self,
        marks: &page_marks::PageMarks,
        path: PathBuf,
        draft: &Draft,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        use crate::canvas::{Coord, ImageFrame};
        use page_marks::{CORNER_NAMES, Choice};
        let dims = Coord::new(f64::from(marks.width), f64::from(marks.height));
        let (panel_w, panel_h) = crate::theme::PAGE_PHOTO_PANEL;
        let panel = Coord::new(panel_w, panel_h);
        let frame = ImageFrame::fit(dims, panel, false, Coord::default());
        let (corners, choice, selected) = (marks.corners, marks.choice, marks.selected);
        let bounds = draft.marks_bounds.clone();
        let outline = crate::canvas::overlay(bounds.clone(), move |b, win| {
            let colour = match choice {
                Choice::AsTaken => return,
                Choice::Found => crate::theme::PAGE_EDGE_FOUND,
                Choice::Marked => crate::theme::PAGE_EDGE_MARKED,
            };
            let at = |i: usize| frame.screen(b, Coord::new(corners[i % 4][0], corners[i % 4][1]));
            let path: Vec<_> = (0..=4).map(at).collect();
            crate::canvas::stroke(win, &path, crate::theme::PAGE_EDGE_HALO, 4.);
            crate::canvas::stroke(win, &path, colour, 2.);
            for i in 0..4 {
                let radius = crate::theme::PAGE_CORNER_RING;
                crate::canvas::ring(win, at(i), radius + 1., crate::theme::PAGE_EDGE_HALO);
                crate::canvas::ring(win, at(i), radius, colour);
            }
            if choice == Choice::Marked {
                crate::canvas::cursor_cross(
                    win,
                    at(selected),
                    8.,
                    crate::theme::PAGE_CORNER_CURSOR,
                );
            }
        });
        let stage = crate::canvas::image_stage(
            "page-photo",
            marks
                .preview
                .clone()
                .map(ImageSource::from)
                .unwrap_or_else(|| path.into()),
            dims,
            panel,
            frame,
            crate::theme::SURFACE_PAGE_PHOTO,
        )
        .role(Role::Image)
        .aria_label(marks.describe())
        .child(outline)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if let Some(p) = bounds.offset(event.position) {
                    let p = frame.original(p);
                    this.change_marks(cx, |marks| marks.place(p.x, p.y));
                    if let Some(marks) = this.desk.draft.as_ref().and_then(|d| d.marks.as_ref()) {
                        this.restore_focus =
                            Some(this.presentation.keys.handle(
                                SharedString::from(format!("corner-{}", marks.selected)),
                                cx,
                            ));
                    }
                }
            }),
        );
        let choices = div()
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_ROW)
            .when(marks.has_found_edges(), |el| {
                el.child(
                    self.choice(
                        "use-found-edges",
                        "Straighten to the edges found",
                        choice == Choice::Found,
                    )
                    .on_click(
                        cx.listener(|this, _, _, cx| this.change_marks(cx, |m| m.use_found())),
                    ),
                )
            })
            .child(
                self.choice("mark-corners", "Mark the corners", choice == Choice::Marked)
                    .on_click(cx.listener(|this, _, _, cx| this.change_marks(cx, |m| m.mark()))),
            )
            .child(
                self.choice("keep-as-taken", "Keep as taken", choice == Choice::AsTaken)
                    .on_click(
                        cx.listener(|this, _, _, cx| this.change_marks(cx, |m| m.keep_as_taken())),
                    ),
            );
        let marking = (choice == Choice::Marked).then(|| {
            let corner_buttons =
                (0..4).fold(
                    div().flex().flex_wrap().gap(crate::theme::GAP_ROW),
                    |el, i| {
                        el.child(
                            self.choice(
                                SharedString::from(format!("corner-{i}")),
                                format!("{} corner", CORNER_NAMES[i]),
                                selected == i,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.change_marks(cx, |m| m.select(i)),
                            )),
                        )
                    },
                );
            let moves = [
                ("Move left", -1, 0),
                ("Move right", 1, 0),
                ("Move up", 0, -1),
                ("Move down", 0, 1),
            ]
            .into_iter()
            .fold(
                div().flex().flex_wrap().gap(crate::theme::GAP_ROW),
                |el, (label, dx, dy)| {
                    el.child(
                        self.link(SharedString::from(format!("corner-{label}")), label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_marks(cx, |m| m.nudge(dx, dy))
                            })),
                    )
                },
            )
            .child(
                self.choice("corner-small-steps", "Small steps", marks.small_steps)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.change_marks(cx, |m| m.toggle_small_steps())
                    })),
            );
            group("corner-marking", "Mark the page corners")
                .flex()
                .flex_col()
                .gap(crate::theme::GAP_ROW)
                .child(words(
                    "corner-instructions",
                    "Choose a corner and use the Move buttons, or click its location on the photo. Saving straightens the photo to your corners.",
                ))
                .child(corner_buttons)
                .child(moves)
        });
        group("page-corners", "Straighten the photo")
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .child(stage)
            .child(status("page-corners-status", marks.summary()))
            .when_some(marks.problem(), |el, problem| {
                el.child(status("page-corners-problem", problem))
            })
            .child(choices)
            .children(marking)
    }

    fn drawing_card(
        &self,
        side: &'static str,
        id: Option<Uuid>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let selected = self
            .desk
            .history
            .iter()
            .find(|drawing| Some(drawing.attempt.id) == id);
        let card = group(SharedString::from(format!("card-{side}")), side)
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .p(crate::theme::INSET_PAD)
            .border_1()
            .border_color(rgb(crate::theme::BORDER))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(crate::theme::LEARNER))
                    .child(side),
            );
        let Some(saved) = selected else {
            return card.child(words(
                "empty",
                if self.desk.history.len() < 2 {
                    "Record another drawing of this lesson to compare it here."
                } else {
                    "Choose a drawing from the list below."
                },
            ));
        };
        let a = &saved.attempt;
        let point = ResumePoint {
            pinup_for: None,
            repetitions_done: None,
            lesson_id: a.lesson_id.clone(),
            version: a.version,
            exercise_id: a.exercise_id.clone(),
        };
        let review = self
            .desk
            .library
            .as_ref()
            .filter(|_| crate::coach::reviewable(&a.lesson_id))
            .map(|library| {
                let library = library.clone();
                let image = saved.image.clone();
                let attempt = a.clone();
                let title = self.attempt_title(a);
                let illustration = crate::saved_work::lesson_of(&self.pack, a)
                    .and_then(|lesson| lesson.asset("compare"))
                    .map(|asset| asset.file.clone());
                self.link(
                    SharedString::from(format!("review-{side}")),
                    "Review this drawing",
                )
                // The two cards show the same buttons: each names its drawing.
                .aria_label(format!("Review this drawing: {title}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    let subject = crate::coach::Subject::saved(
                        attempt.clone(),
                        title.clone(),
                        image.clone(),
                        illustration.clone(),
                        library.clone(),
                    );
                    this.review_for(subject, window, cx)
                }))
            });
        let image = saved.image.clone();
        let title = self.attempt_title(a);
        let own_caption =
            labels::own_caption(a, self.lesson_title(&a.lesson_id)).map(str::to_owned);
        let heading = own_caption.clone().unwrap_or_else(|| title.clone());
        let details = own_caption.map(|_| title.clone());
        let reference = crate::saved_work::lesson_of(&self.pack, a)
            .and_then(|lesson| {
                lesson
                    .asset("study")
                    .or_else(|| {
                        lesson
                            .steps
                            .iter()
                            .find(|step| step.id == a.exercise_id)
                            .and_then(|step| step.asset.as_deref())
                            .and_then(|id| lesson.asset(id))
                    })
                    .or_else(|| lesson.assets.first())
            })
            .map(|asset| (asset.file.clone(), asset.description.clone()));
        let guides = self
            .link(
                SharedString::from(format!("guides-{side}")),
                "Measure a proportion",
            )
            .aria_label(format!("Measure a proportion on {title}"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.guides_for(
                    image.clone(),
                    false,
                    title.clone(),
                    reference.clone(),
                    window,
                    cx,
                )
            }));
        let alternative = format!("Photo of the page, {heading}");
        let revisit = format!("Revisit lesson: {heading}");
        card.child(super::accessibility::heading("title", 3, heading).font_family(crate::theme::DISPLAY_FAMILY).text_xl())
            .when_some(details, |el, details| el.child(div().text_sm().child(words("caption", details))))
            .when_some(saved.image.as_ref(),|el,image|el.child(picture("photo", alternative).relative().w_full().h(px(190.)).child(img(image.clone()).absolute().top_0().left_0().size_full().object_fit(ObjectFit::Contain))))
            .when(a.media.is_none(), |el|el.child(words("paper-only",format!("Paper only · {}", a.paper_page.as_deref().unwrap_or("Paper study")))))
            .when_some(saved.image_error.as_ref(),|el,error|el.child(words("photo-error", format!("Photo unavailable. {error}"))))
            .when(!a.judgment.observation.is_empty(),|el|el.child(words("observation", a.judgment.observation.clone())))
            .child(self.check_disclosure(side, a, cx))
            .child(self.check_status(saved, side, cx))
            .child(guides).when_some(review, |el, button| el.child(button))
            .child(self.link(SharedString::from(format!("open-study-{side}")),"Revisit lesson").aria_label(revisit).on_click(cx.listener(move|this,_,win,cx|{
                if this.restore_position(&point){this.leave_desk(win,cx);this.checkpoint(cx);}
                else{this.desk.message=Some("The step this drawing was made at is no longer in the lesson. The drawing and its check are kept here.".into());cx.notify();}
            })))
    }

    fn compare_sheet(&mut self, partner: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let find = |id| self.desk.history.iter().find(|d| Some(d.attempt.id) == id);
        let Some((left, right)) = find(self.desk.sheet).zip(find(Some(partner))) else {
            return;
        };
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let pair = |drawing: &SavedDrawing| (drawing.attempt.clone(), drawing.image.clone());
        let (earlier, later) = if (left.attempt.captured_at_ms, left.attempt.id)
            <= (right.attempt.captured_at_ms, right.attempt.id)
        {
            (pair(left), pair(right))
        } else {
            (pair(right), pair(left))
        };
        let label = |attempt: &Attempt| {
            let details = self.attempt_title(attempt);
            labels::own_caption(attempt, self.lesson_title(&attempt.lesson_id)).map_or_else(
                || details.clone(),
                |caption| format!("{caption} · {details}"),
            )
        };
        let titles = (label(&earlier.0), label(&later.0));
        let skill = (left.attempt.skill_id == right.attempt.skill_id)
            .then(|| self.skill_title(&left.attempt.skill_id));
        self.open_light_table(
            crate::revision::Pair {
                earlier,
                later,
                titles,
                skill,
            },
            library,
            window,
            cx,
        );
    }

    fn empty_drawer_hint(&self) -> Option<String> {
        (self.desk.screen == Some(Screen::Sketchbook)
            && !self.desk.flat.inspecting
            && self.desk.history.is_empty()
            && self.desk.library.is_some()
            && !self.desk.loading_history
            && self.desk.message.is_none())
        .then(|| format!(
            "Your lesson is “{}”. When your drawing is ready, choose Record drawing to save your first page here. A photo is optional.",
            self.lesson().title
        ))
    }

    fn sketchbook(&self, cx: &mut Context<Self>) -> Div {
        let panel = div().flex().flex_col().gap(crate::theme::GAP_BLOCK);
        if self.desk.loading_history {
            return panel.child(words("loading", "Opening your drawings…"));
        }
        if self.desk.history.is_empty() {
            return panel.when_some(self.empty_drawer_hint(), |el, hint| {
                el.child(words("empty-sketchbook", hint)).child(
                    div().flex().child(
                        self.link("first-drawing-at-easel", FIRST_DRAWING_ACTION)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.show_room(super::shell::Room::Easel, false, window, cx);
                            })),
                    ),
                )
            });
        }
        let go_back = self
            .link("flat-back", self.desk.flat.back_label(self.closing()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.back_to_drawers(cx);
            }));
        let mut actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .child(go_back)
            .when(self.desk.history.len() > 1, |row| {
                row.child(self.compare_button(cx))
            });
        if let Some(id) = self.desk.sheet {
            let pair = default_pair(&self.desk.history, None, Some(id), |a, b| {
                crate::saved_work::same_lesson(&self.pack, a, b)
            });
            if let (Some(other), Some(selected)) = pair {
                let first =
                    self.desk.history.iter().rev().find(|drawing| {
                        drawing.attempt.id == other || drawing.attempt.id == selected
                    });
                let label = if first.is_some_and(|drawing| drawing.attempt.id == selected) {
                    "Compare with next attempt"
                } else {
                    "Compare with first attempt"
                };
                actions = actions.child(self.link("flat-early", label).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.compare_sheet(other, window, cx);
                        cx.notify();
                    },
                )));
            }
        }
        panel
            .child(actions)
            .child(self.drawing_card("Saved drawing", self.desk.sheet, cx))
    }

    pub(super) fn study_view(&self, compact: bool, window: &Window, cx: &mut Context<Self>) -> Div {
        if self.desk.screen == Some(Screen::Sketchbook)
            && !self.desk.flat.inspecting
            && let Some(recall) = &self.desk.flat.recall
        {
            return self.recall_screen(recall, compact, cx);
        }
        let capture = self.desk.screen == Some(Screen::Capture);
        let title = match self.desk.screen {
            Some(Screen::Capture) => "Record your drawing",
            Some(Screen::Evidence) => "Skill evidence",
            Some(Screen::Portfolio) => "Your portfolio",
            _ => "Sketchbook",
        };
        // The title and its controls keep a gap between them, and the controls wrap under the
        // title as one group when the band is too narrow for both.
        let controls =
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(crate::theme::GAP_ROW)
                .child(self.display_toggle(cx))
                .when(
                    crate::pilot_lookup_enabled()
                        && self.desk.screen == Some(Screen::Sketchbook)
                        && !self.desk.flat.inspecting,
                    |bar| {
                        bar.child(self.link("recall-open", "Find earlier studies").on_click(
                            cx.listener(|this, _, window, cx| this.open_recall(window, cx)),
                        ))
                    },
                )
                .when(
                    matches!(
                        self.desk.screen,
                        Some(Screen::Sketchbook | Screen::Portfolio)
                    ),
                    |el| {
                        el.child(self.link("portable-library", "Backup / restore").on_click(
                            cx.listener(|this, _, window, cx| this.open_archive(window, cx)),
                        ))
                    },
                )
                .when(self.desk.screen == Some(Screen::Sketchbook), |el| {
                    el.child(
                        self.link("practice-suggestions", "Practice suggestions")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.show_room(super::shell::Room::Desk, false, window, cx);
                                this.desk.practice_open = true;
                                this.restore_focus = Some(
                                    this.presentation
                                        .keys
                                        .handle(this.suggested_action_id(), cx),
                                );
                            })),
                    )
                    .child(
                        self.link("open-portfolio", "Portfolio")
                            .on_click(cx.listener(|this, _, _, cx| this.open_portfolio(cx))),
                    )
                })
                .when(self.desk.screen == Some(Screen::Sketchbook), |el| {
                    el.child(
                        self.link("skill-evidence", "Skill evidence")
                            .on_click(cx.listener(|this, _, _, cx| this.open_evidence(cx))),
                    )
                })
                .when(
                    matches!(self.desk.screen, Some(Screen::Evidence | Screen::Portfolio)),
                    |el| {
                        el.child(
                            self.link("return-sketchbook", "Sheet drawers")
                                .on_click(cx.listener(|this, _, _, cx| this.open_sketchbook(cx))),
                        )
                    },
                )
                .when(self.empty_drawer_hint().is_none(), |el| {
                    el.child(
                        self.link("back-to-drawing", "Return to drawing").on_click(
                            cx.listener(|this, _, window, cx| this.leave_desk(window, cx)),
                        ),
                    )
                });
        let header = div()
            .flex()
            .justify_between()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .px(crate::theme::DESK_BAND_PAD_X)
            .py(crate::theme::DESK_BAND_PAD_Y)
            .border_b_1()
            .border_color(rgb(crate::theme::BORDER))
            .child(
                heading("desk-title", 1, title)
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_2xl(),
            )
            .child(controls);
        // Keep one live region mounted as the learner moves between a sheet and its drawer.
        let desk = div()
            .on_drop(cx.listener(Self::drop_photo))
            .when_some(self.desk.message.clone(), |el, message| {
                el.child(status("desk-message", message))
            });
        if self.populated_drawer() {
            if compact && self.desk.flat.tools_open {
                return desk
                    .child(self.drawer_tools_button(cx))
                    .child(self.flat_grid(true, window, cx))
                    .child(header);
            }
            return desk
                .size_full()
                .min_h_0()
                .flex()
                .flex_col()
                .when(!compact, |el| el.child(header))
                .child(self.flat_grid(compact, window, cx));
        }
        let desk = desk.child(header);
        // The header stays put unless the whole page scrolls; the body always scrolls.
        self.presentation.keys.region(Some(&self.desk.scroll));
        let content = if self.desk.screen == Some(Screen::Portfolio) {
            self.portfolio_view(cx).into_any_element()
        } else if self.desk.screen == Some(Screen::Evidence) {
            self.evidence_view(cx).into_any_element()
        } else if capture && self.desk.draft.is_none() {
            div().into_any_element()
        } else if capture {
            self.capture_form(cx).into_any_element()
        } else {
            self.sketchbook(cx).into_any_element()
        };
        // The desk is one sheet on the bench, under its header band.
        let body = div()
            .w(self.room_column(window, 960.))
            .mx_auto()
            .my(crate::theme::GAP_SECTION)
            .map(crate::theme::sheet)
            .px(crate::theme::DESK_PAD_X)
            .py(crate::theme::DESK_PAD_Y)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .when(self.desk.opening, |el| {
                el.child(words("opening", "Opening local library…"))
            })
            .when_some(self.desk.opening_error.as_ref(), |el, (error, details)| {
                let retry = self
                    .link("retry-library", "Retry local library")
                    .on_click(cx.listener(|this, _, window, cx| this.open_library(window, cx)));
                // The details name files on this computer: copied for support, never shown.
                let details = details.clone();
                let copy = self.link("copy-library-details", "Copy details for support").on_click(
                    cx.listener(move |this, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(details.clone()));
                        this.desk.message = Some(
                            "Details copied. Paste them into a message to whoever helps you with the studio."
                                .into(),
                        );
                        cx.notify();
                    }),
                );
                el.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(crate::theme::GAP_ROW)
                        .border_l_2()
                        .border_color(rgb(crate::theme::ACCENT))
                        .pl(crate::theme::INDENT)
                        .child(words(
                            "library-unavailable",
                            "The local library is unavailable. You can keep drawing on paper.",
                        ))
                        .child(div().text_sm().child(words("library-error", error.clone())))
                        .child(div().flex().flex_wrap().gap(crate::theme::GAP_ROW).child(retry).child(copy)),
                )
            })
            .child(content);
        if compact {
            // The whole page scrolls; the desk still reaches the bottom of the window,
            // so a drop below short content lands on it.
            return desk.min_h_full().child(body);
        }
        desk.size_full().min_h_0().flex().flex_col().child(
            div()
                .id("study-scroll")
                .track_scroll(&self.desk.scroll)
                .overflow_y_scroll()
                .flex_1()
                .min_h_0()
                .child(body),
        )
    }
}

impl Player {
    /// Read the exact snapshots currently selected in the native window.
    pub(super) fn desk_reading_view(&self, compact: bool) -> anyhow::Result<(String, String)> {
        use crate::printing::escape_html as html;
        if self.desk.screen == Some(Screen::Portfolio) {
            return Ok(self.edition_reading_view());
        }
        if self.desk.screen == Some(Screen::Capture) {
            let mut body = String::from(
                "<h1>Record your drawing</h1><p>The notebook page field receives focus first and offers the page after your last saved drawing; typing a page number replaces it. Tab to No notebook page and press Space for a loose sheet. Tab again to one optional line for something you noticed, then to Choose photo, which opens the file picker for a PNG or JPEG of your page. You can also drop the photo file onto the window. The studio then looks for the page's edges on a darker surface and outlines them. Choose Straighten to the edges found, Mark the corners, or Keep as taken. To mark, choose a corner, then use Move left, Move right, Move up and Move down, with Small steps for fine placement, or click the photo where the corner is; each click places the chosen corner and selects the next. Saving straightens the photo so it lines up with your other pages; the original photo is kept unchanged. More details holds the caption, skill and a typed photo path. Save with Control–Enter on Linux or Command–Enter on Mac. Answer the check later from the drawing in your sketchbook.</p>",
            );
            if let Some(draft) = &self.desk.draft {
                body.push_str(&format!(
                    "<h2>Check your drawing</h2><p>{}</p>",
                    html(&draft.attempt.criterion_prompt)
                ));
            }
            return Ok(("Record your drawing".into(), body));
        }
        if self.desk.screen == Some(Screen::Evidence) {
            return Ok(self.evidence_reading());
        }
        if !self.desk.flat.inspecting {
            return Ok(self.flat_index_reading(compact));
        }
        let title = "Saved drawing";
        let mut body = format!(
            "<h1>{title}</h1><p>{}.</p>",
            self.desk.flat.back_label(self.closing())
        );
        if self.desk.history.len() > 1 {
            body.push_str(
                "<p>Compare with another drawing lets you choose a partner from any drawer.</p>",
            );
        }
        if let Some(drawing) = self
            .desk
            .history
            .iter()
            .find(|d| Some(d.attempt.id) == self.desk.sheet)
        {
            let a = &drawing.attempt;
            let details = self.attempt_title(a);
            let caption =
                labels::own_caption(a, self.lesson_title(&a.lesson_id)).unwrap_or(&details);
            if caption != details {
                body.push_str(&format!("<p>{}</p>", html(&details)));
            }
            let lesson = crate::saved_work::lesson_of(&self.pack, a);
            body.push_str(&format!(
                "<h3>{}</h3><p>Drawn at {}.</p>",
                html(caption),
                html(&closing::made_at(lesson, &a.exercise_id))
            ));
            if let Some(page) = &a.paper_page {
                body.push_str(&format!("<p>Notebook and page. {}</p>", html(page)));
            }
            if let Some(path) = &drawing.image {
                body.push_str(&super::accessibility::reading_image(
                    path,
                    &format!("{title}. {caption}"),
                )?);
            }
            body.push_str(&format!(
                "<p>Check. {}</p><p>Observation. {}</p>",
                html(&a.criterion_prompt),
                html(&a.judgment.observation)
            ));
            body.push_str(&format!("<p>{}</p>", html(&evidence::checked(&a.judgment))));
            for earlier in &drawing.previous_answers {
                body.push_str(&format!(
                    "<p>{}</p>",
                    html(&evidence::earlier_answer(earlier))
                ));
            }
        } else {
            body.push_str("<p>Opening your drawing…</p>");
        }
        Ok((title.into(), body))
    }
}

#[cfg(test)]
mod tests {
    use super::{SavedDrawing, accept_drop, accept_photo, default_pair};

    #[test]
    fn every_refused_drop_has_a_plain_reason_whether_or_not_a_draft_is_open() {
        // `accept_drop` does not look at the draft or the screen, so a .txt dropped
        // on the sketchbook, portfolio or skill evidence with no draft is refused
        // in the same words as on the record form.
        let not_photo = "That file is not a PNG or JPEG photo. Choose a .png, .jpg or .jpeg file.";
        assert_eq!(
            accept_drop(&[PathBuf::from("/a/notes.txt")], false),
            Err(not_photo)
        );
        assert!(
            accept_drop(&[], false)
                .unwrap_err()
                .starts_with("No file arrived")
        );
        let two = [PathBuf::from("/a/1.png"), PathBuf::from("/a/2.jpg")];
        assert!(
            accept_drop(&two, false)
                .unwrap_err()
                .starts_with("Add one photo at a time")
        );
        assert!(
            accept_drop(&[PathBuf::from("/a/page.png")], true)
                .unwrap_err()
                .starts_with("Retry or edit the interrupted drawing")
        );
        assert_eq!(
            accept_drop(&[PathBuf::from("/a/page.png")], false),
            Ok(PathBuf::from("/a/page.png"))
        );
    }
    use std::path::PathBuf;
    use studio_library::{Attempt, Judgment, JudgmentSource, Outcome, PracticeMode, Uuid};

    fn saved(lesson: &str, at: i64) -> SavedDrawing {
        SavedDrawing {
            previous_answers: Vec::new(),
            attempt: Attempt {
                practice_only: None,
                id: Uuid::new_v4(),
                captured_at_ms: at,
                lesson_id: lesson.into(),
                version: 1,
                exercise_id: "first-draft".into(),
                criterion_id: "opening".into(),
                criterion_prompt: "Which edge changed?".into(),
                skill_id: "negative-space".into(),
                mode: PracticeMode::Guided,
                caption: String::new(),
                paper_page: None,
                project_id: None,
                media: None,
                judgment: Judgment {
                    source: JudgmentSource::SelfReview,
                    outcome: Outcome::Unreviewed,
                    observation: String::new(),
                },
            },
            image: None,
            image_error: None,
        }
    }

    #[test]
    fn a_lessons_first_save_is_the_first_drawing_and_the_next_is_the_comparison() {
        let first = saved("mug", 1);
        let id = |s: &SavedDrawing| Some(s.attempt.id);
        let by_version =
            |a: &Attempt, b: &Attempt| a.lesson_id == b.lesson_id && a.version == b.version;
        // Just saved: the save sets the comparison side and clears the first side.
        let history = vec![first];
        let pair = default_pair(&history, None, id(&history[0]), by_version);
        assert_eq!(pair, (id(&history[0]), None));
        // Reopening the sketchbook keeps it there, never on both sides.
        assert_eq!(default_pair(&history, pair.0, pair.1, by_version), pair);
        // A second save of the same lesson, after another lesson's drawing.
        let history = vec![
            saved("mug", 3),
            saved("marks", 2),
            history[0].clone_drawing(),
        ];
        assert_eq!(
            default_pair(&history, None, id(&history[0]), by_version),
            (id(&history[2]), id(&history[0]))
        );
        // Opening the sketchbook with nothing chosen shows the same pair.
        assert_eq!(
            default_pair(&history, None, None, by_version),
            (id(&history[2]), id(&history[0]))
        );
        // A first save of another lesson is that lesson's first drawing.
        let history = vec![saved("values", 4), saved("mug", 3)];
        assert_eq!(
            default_pair(&history, None, id(&history[0]), by_version),
            (id(&history[0]), None)
        );
    }

    #[test]
    fn a_drawing_saved_before_the_lesson_gained_pictures_is_still_its_first_drawing() {
        let id = |s: &SavedDrawing| Some(s.attempt.id);
        let mut later = saved("mug", 3);
        later.attempt.version = 2;
        let history = vec![later, saved("marks", 2), saved("mug", 1)];
        // The studio pairs drawings that the installed lesson still holds, whatever their version.
        let held = |a: &Attempt, b: &Attempt| a.lesson_id == b.lesson_id;
        assert_eq!(
            default_pair(&history, None, None, held),
            (id(&history[2]), id(&history[0]))
        );
        // Without that, the earlier version's drawing is never offered as the first drawing.
        let by_version =
            |a: &Attempt, b: &Attempt| a.lesson_id == b.lesson_id && a.version == b.version;
        assert_eq!(
            default_pair(&history, None, None, by_version),
            (id(&history[0]), None)
        );
    }

    impl SavedDrawing {
        fn clone_drawing(&self) -> Self {
            SavedDrawing {
                previous_answers: self.previous_answers.clone(),
                attempt: self.attempt.clone(),
                image: self.image.clone(),
                image_error: self.image_error.clone(),
            }
        }
    }

    #[test]
    fn one_png_or_jpeg_with_a_full_path_is_accepted_from_any_source() {
        for name in [
            "/a/page.png",
            "/a/page.PNG",
            "/a/page.jpg",
            "/a/Page 4.JPEG",
            "/a/p.jpeg",
        ] {
            assert_eq!(
                accept_photo(&[PathBuf::from(name)]),
                Ok(PathBuf::from(name))
            );
        }
    }

    #[test]
    fn other_files_get_a_plain_reason() {
        let not_photo = "That file is not a PNG or JPEG photo. Choose a .png, .jpg or .jpeg file.";
        for name in [
            "/a/page.gif",
            "/a/page.heic",
            "/a/notes.txt",
            "/a/folder",
            "/a/png",
            "/a/.png",
        ] {
            assert_eq!(
                accept_photo(&[PathBuf::from(name)]),
                Err(not_photo),
                "{name}"
            );
        }
        assert_eq!(
            accept_photo(&[PathBuf::from("page.png")]),
            Err("Type the photo's full path, starting with /.")
        );
        assert!(
            accept_photo(&[])
                .unwrap_err()
                .starts_with("No file arrived")
        );
        let two = [PathBuf::from("/a/1.png"), PathBuf::from("/a/2.png")];
        assert!(
            accept_photo(&two)
                .unwrap_err()
                .starts_with("Add one photo at a time")
        );
    }
}
