# Keyboard actions

<!-- Generated from crates/studio/src/keymap.rs. Regenerate with:
     UPDATE_KEYBOARD_TABLE=1 cargo test --locked --offline -p drawing-studio keyboard_table -->

Every studio shortcut is a named GPUI action bound in a key context. Each view declares its context and handles the actions; no view matches key names. `secondary` means Command on macOS and Control on Linux. Where both `ctrl` and `cmd` rows appear, either modifier works on either system.

| Context | Where it applies |
| --- | --- |
| `Studio` | The main studio window on every screen, including while a text field has focus |
| `Studio && !Input` | The main studio window when no text field has focus, so typed letters stay in the field |
| `Lesson` | The lesson stage |
| `Reference` | Lamp mode: the window dimmed to the reference, at the same size and place |
| `AcrossDesk` | The current instruction in large type; F8 returns to the Easel |
| `Catalog && !Input` | The lesson catalogue outside its question field |
| `Demo` | A step's demonstration, while focus is on its plate, scrubber or buttons |
| `Rail` | The room rail at the main window's left edge, while one of its rooms has focus |
| `Desk && !Input` | Sketchbook, record form, portfolio and skill evidence, outside text fields |
| `Guides` | The comparison guides on the Easel |
| `LightTable && !Input` | The light table on the Easel, outside its text fields |
| `Terrain` | The terrain profile on the Bench |
| `TileGrid` | The tile preview's outline grid |
| `Choices` | Tonight’s study on the Desk, while one of its controls has focus |
| `Studio > ToolFrame` | A mounted room tool while its frame, buttons or fields hold focus |
| `MenuShell` | The main window with its in-window menu bar (Linux, or macOS with `DLE_STUDIO_INWINDOW_MENU`), wherever focus is inside it |
| `MenuBar` | The in-window menu bar while one of its menus is open |

The main window is one window with four rooms on a rail at its left edge: the Desk, the Easel (the lesson, with the catalog above it), the Sketchbook (saved drawings, portfolio and skill evidence) and the Bench (the workshop tools). The Desk and the Bench are the key contexts `Studio Home` and `Studio Bench`, which answer the `Studio` keys only. Tab moves from the rail into the room and on to the room's actions. Escape goes back one level and ends on the rail. On the rail, Up and Down move between rooms as in a tab list without showing them, and Enter or Space shows the room with focus; while the rail has focus, the keys of the `Lesson`, `Reference`, `Catalog` and `Desk` contexts do nothing, and only the `Studio` keys still act.

A letter means one thing wherever it is bound: B, L, S, R, Escape, F1 and F2 each name a single action. The record action (S) records a drawing in the studio and a path in the terrain profile.

Nothing in a lesson advances on a timer. Left and Right move one step at a time through the whole lesson, and each stage of a worked example is a step. Space and Shift–Space move forward and back through the stages of the worked example on screen and stop at its first and last stage, so they never leave the example.

A demonstration plays only when the learner asks. D moves focus to the step's demonstration; there Space plays and pauses, Left and Right step one stroke, Up and Down change the speed, Escape returns focus to the step, and the letter keys still work as on the lesson.

| Keys | Action | Context | What it does |
| --- | --- | --- | --- |
| `?` | `studio::ShowKeycaps` | `Studio && !Input` | Show the current shortcuts on controls while held |
| `shift-/` | `studio::ShowKeycaps` | `Studio && !Input` | Show keycaps on layouts that report Shift and slash |
| `secondary-q` | `studio::QuitStudio` | global | Quit the studio |
| `f1` | `studio::ReadingView` | `Studio` | Open the reading view, a transcript of the screen, in the browser |
| `f2` | `studio::DisplayControls` | `Studio` | Show or hide display controls |
| `f8` | `studio::AcrossDesk` | `Lesson || AcrossDesk` | Show the current instruction in large type or return to the Easel |
| `f5` | `studio::DrawingHelp` | `Lesson` | Find help with the marks on your page |
| `f6` | `studio::TechniqueLibrary` | `Lesson` | Browse the techniques in this lesson pack |
| `f9` | `studio::FollowAlong` | `Lesson` | Open the one-minute line and ellipse warm-up |
| `ctrl-=` | `studio::LargerText` | `Studio` | Larger studio text |
| `ctrl-+` | `studio::LargerText` | `Studio` | Larger studio text |
| `cmd-=` | `studio::LargerText` | `Studio` | Larger studio text |
| `cmd-+` | `studio::LargerText` | `Studio` | Larger studio text |
| `ctrl--` | `studio::SmallerText` | `Studio` | Smaller studio text |
| `cmd--` | `studio::SmallerText` | `Studio` | Smaller studio text |
| `ctrl-0` | `studio::DefaultText` | `Studio` | Restore 100% text |
| `cmd-0` | `studio::DefaultText` | `Studio` | Restore 100% text |
| `pageup` | `studio::ScrollPageUp` | `Studio` | Scroll the lesson or desk up (not the catalog) |
| `pagedown` | `studio::ScrollPageDown` | `Studio` | Scroll the lesson or desk down (not the catalog) |
| `escape` | `studio::Dismiss` | `Studio` | Back one level: close display controls or the active tool; else return from portfolio or skill evidence to the sketchbook, close the record form, leave reference view, close the More tray or fold the clock's actions; from a demonstration, return focus to the step; on the lesson, open the catalog; on a room's first screen, move focus to the rail |
| `ctrl-enter` | `studio::SaveDrawing` | `Studio` | Save the record form |
| `cmd-enter` | `studio::SaveDrawing` | `Studio` | Save the record form |
| `b` | `studio::OpenSketchbook` | `Studio && !Input` | Open the sketchbook (not in reference view) |
| `l` | `studio::AllLessons` | `Studio && !Input` | Open the lesson catalog, or close it (not in reference view) |
| `s` | `studio::Record` | `Studio && !Input` | Record a drawing for the current lesson (not in the catalog or reference view) |
| `p` | `studio::OpenPortfolio` | `Desk && !Input` | Open the portfolio |
| `e` | `studio::OpenEvidence` | `Desk && !Input` | Open skill evidence |
| `left` | `studio::PreviousStage` | `Lesson` | Previous step, including each stage of a worked example |
| `right` | `studio::NextStage` | `Lesson` | Next step, including each stage of a worked example |
| `h` | `studio::ToggleExample` | `Lesson` | Hide or show the example |
| `space` | `studio::NextExampleStage` | `Lesson` | Next stage of the worked example; stops at its last stage (a focused button takes Space) |
| `shift-space` | `studio::PreviousExampleStage` | `Lesson` | Previous stage of the worked example; stops at its first stage |
| `r` | `studio::ReferenceView` | `Lesson || Reference` | Dim the window to the reference, or return to the step |
| `=` | `studio::ZoomIn` | `Lesson || Reference` | Zoom the example in |
| `+` | `studio::ZoomIn` | `Lesson || Reference` | Zoom the example in |
| `-` | `studio::ZoomOut` | `Lesson || Reference` | Zoom the example out |
| `g` | `studio::UseThisSkill` | `Lesson || (Catalog && !Input)` | Show lessons that use this skill |
| `k` | `studio::PrintExercise` | `Lesson` | Print the exercise card |
| `shift-k` | `studio::PrintLessonPacket` | `Lesson` | Print the whole lesson with its captioned storyboards |
| `v` | `studio::ComparisonGuides` | `Lesson` | Open the comparison guides |
| `c` | `studio::ReviewDrawing` | `Lesson` | Review the drawing against its available criterion |
| `t` | `studio::LessonTool` | `Lesson` | Open the terrain profile or tile preview (map and tessellation lessons) |
| `up` | `studio::SelectPrevious` | `Catalog && !Input` | Select the previous lesson |
| `down` | `studio::SelectNext` | `Catalog && !Input` | Select the next lesson |
| `enter` | `studio::OpenLesson` | `Catalog && !Input` | Open the selected lesson (a focused button takes Enter) |
| `i` | `studio::IndependentPrompt` | `Catalog && !Input` | Open the selected lesson's independent prompt |
| `e` | `studio::WorkedExample` | `Catalog && !Input` | Open the selected lesson's worked example |
| `p` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow the first prerequisite |
| `1` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 1 |
| `2` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 2 |
| `3` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 3 |
| `4` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 4 |
| `5` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 5 |
| `6` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 6 |
| `7` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 7 |
| `8` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 8 |
| `9` | `studio::FollowPrerequisite` | `Catalog && !Input` | Follow prerequisite 9 |
| `backspace` | `studio::PreviousSelection` | `Catalog && !Input` | Return to the previous selection |
| `m` | `studio::CycleComparison` | `LightTable && !Input` | Cycle split, onion skin and A/B blink |
| `left` | `studio::MoveCursor` | `LightTable && !Input` | Move the divider left, reduce opacity or show the earlier drawing |
| `right` | `studio::MoveCursor` | `LightTable && !Input` | Move the divider right, increase opacity or show the later drawing |
| `escape` | `studio::Dismiss` | `Guides` | Close the comparison guides |
| `left` | `studio::MoveCursor` | `Guides` | Move the cursor left |
| `right` | `studio::MoveCursor` | `Guides` | Move the cursor right |
| `up` | `studio::MoveCursor` | `Guides` | Move the cursor up |
| `down` | `studio::MoveCursor` | `Guides` | Move the cursor down |
| `space` | `studio::MarkPoint` | `Guides` | Mark the cursor position |
| `1` | `studio::Predict` | `Guides` | Predict: AC is shorter |
| `2` | `studio::Predict` | `Guides` | Predict: about equal |
| `3` | `studio::Predict` | `Guides` | Predict: AC is longer |
| `backspace` | `studio::UndoMark` | `Guides` | Undo the last mark |
| `enter` | `studio::CheckWork` | `Guides` | Reveal the check |
| `h` | `studio::RepeatUnaided` | `Guides` | Dismiss the check and repeat unaided |
| `z` | `studio::ToggleZoom` | `Guides` | Change zoom |
| `n` | `studio::StartAgain` | `Guides` | Start again |
| `escape` | `studio::Dismiss` | `Terrain` | Close the terrain profile |
| `left` | `studio::MoveCursor` | `Terrain` | Move the cursor left |
| `right` | `studio::MoveCursor` | `Terrain` | Move the cursor right |
| `up` | `studio::MoveCursor` | `Terrain` | Move the cursor up |
| `down` | `studio::MoveCursor` | `Terrain` | Move the cursor down |
| `shift-left` | `studio::MoveCursor` | `Terrain` | Move four steps left |
| `shift-right` | `studio::MoveCursor` | `Terrain` | Move four steps right |
| `shift-up` | `studio::MoveCursor` | `Terrain` | Move four steps up |
| `shift-down` | `studio::MoveCursor` | `Terrain` | Move four steps down |
| `space` | `studio::MarkPoint` | `Terrain` | Mark the cursor position |
| `w` | `studio::WestEast` | `Terrain` | Use the west–east example path |
| `n` | `studio::StartAgain` | `Terrain` | Start a new path |
| `enter` | `studio::CheckWork` | `Terrain` | Check crossings |
| `s` | `studio::Record` | `Terrain` | Record the path |
| `c` | `studio::CopyProfiles` | `Terrain` | Copy recorded profiles |
| `left` | `studio::MoveCursor` | `TileGrid` | Move the outlined point left |
| `right` | `studio::MoveCursor` | `TileGrid` | Move the outlined point right |
| `up` | `studio::MoveCursor` | `TileGrid` | Move the outlined point up |
| `down` | `studio::MoveCursor` | `TileGrid` | Move the outlined point down |
| `shift-left` | `studio::MoveCursor` | `TileGrid` | Move four steps left |
| `shift-right` | `studio::MoveCursor` | `TileGrid` | Move four steps right |
| `shift-up` | `studio::MoveCursor` | `TileGrid` | Move four steps up |
| `shift-down` | `studio::MoveCursor` | `TileGrid` | Move four steps down |
| `enter` | `studio::MarkPoint` | `TileGrid` | Add the outlined point |
| `space` | `studio::MarkPoint` | `TileGrid` | Add the outlined point |
| `down` | `studio::NextChoice` | `Choices` | Show another choice |
| `t` | `studio::OpenSuggested` | `Choices` | Try the short exercise, or open the foundation |
| `p` | `studio::OpenProject` | `Choices` | Open the project |
| `e` | `studio::OpenEarlierStudy` | `Choices` | Open the earlier study |
| `d` | `studio::DelayedRevisit` | `Choices` | Try a delayed revisit |
| `o` | `studio::OpenOriginalStudy` | `Choices` | Open the original study |
| `l` | `studio::AllLessons` | `Choices` | Choose any lesson in the catalog |
| `d` | `studio::FocusDemonstration` | `Lesson` | Move focus to the step's demonstration |
| `space` | `studio::DemoPlayPause` | `Demo` | Play or pause the demonstration (a focused button takes Space) |
| `left` | `studio::DemoPreviousStroke` | `Demo` | Back one stroke, or to the previous still |
| `right` | `studio::DemoNextStroke` | `Demo` | Forward one stroke, or to the next still |
| `shift-left` | `studio::DemoBack` | `Demo` | Scrub back a twentieth of the demonstration |
| `shift-right` | `studio::DemoForward` | `Demo` | Scrub forward a twentieth of the demonstration |
| `home` | `studio::DemoStart` | `Demo` | Go to the start, or the first still |
| `end` | `studio::DemoEnd` | `Demo` | Go to the end, or the last still |
| `up` | `studio::DemoFaster` | `Demo` | Faster, up to full speed |
| `down` | `studio::DemoSlower` | `Demo` | Slower, down to a quarter speed |
| `tab` | `studio::FocusNext` | `Studio > ToolFrame` | Move focus to the next control |
| `shift-tab` | `studio::FocusPrevious` | `Studio > ToolFrame` | Move focus to the previous control |
| `m` | `studio::ToggleClock` | `Lesson` | Hide the studio clock for this session, or show it again |
| `w` | `studio::PauseClock` | `Lesson` | Pause or resume the studio clock |
| `x` | `studio::ExtendClock` | `Lesson` | Add a minute to the studio clock |
| `cmd-1` | `studio::ShowDesk` | `Studio` | Show the Desk |
| `ctrl-1` | `studio::ShowDesk` | `Studio` | Show the Desk |
| `cmd-2` | `studio::ShowEasel` | `Studio` | Show the Easel: the lesson |
| `ctrl-2` | `studio::ShowEasel` | `Studio` | Show the Easel: the lesson |
| `cmd-3` | `studio::ShowFlatFile` | `Studio` | Go to the Sketchbook room |
| `ctrl-3` | `studio::ShowFlatFile` | `Studio` | Go to the Sketchbook room |
| `cmd-4` | `studio::ShowBench` | `Studio` | Show the Bench: the workshop tools |
| `ctrl-4` | `studio::ShowBench` | `Studio` | Show the Bench: the workshop tools |
| `up` | `studio::RailPrevious` | `Rail` | Move to the room above on the rail, without showing it |
| `down` | `studio::RailNext` | `Rail` | Move to the room below on the rail, without showing it |
| `f10` | `studio::OpenMenuBar` | `MenuShell` | Open the first menu of the in-window menu bar, or close the open menu |
| `alt-d` | `studio::OpenMenu` | `MenuShell` | Open the Drawing Studio menu (in-window menu bar on macOS) |
| `alt-f` | `studio::OpenMenu` | `MenuShell` | Open the File menu |
| `alt-v` | `studio::OpenMenu` | `MenuShell` | Open the View menu |
| `alt-g` | `studio::OpenMenu` | `MenuShell` | Open the Go menu |
| `alt-l` | `studio::OpenMenu` | `MenuShell` | Open the Lesson menu |
| `alt-c` | `studio::OpenMenu` | `MenuShell` | Open the Catalog menu |
| `alt-t` | `studio::OpenMenu` | `MenuShell` | Open the Tools menu |
| `alt-p` | `studio::OpenMenu` | `MenuShell` | Open the Practice menu |
| `alt-w` | `studio::OpenMenu` | `MenuShell` | Open the Window menu (in-window menu bar on macOS) |
| `alt-h` | `studio::OpenMenu` | `MenuShell` | Open the Help menu |
| `left` | `studio::PreviousMenu` | `MenuBar` | Open the menu to the left (from an item without a submenu) |
| `right` | `studio::NextMenu` | `MenuBar` | Open the menu to the right (from an item without a submenu) |
| `secondary-w` | `studio::CloseWindow` | global | Close the front window |
| `ctrl-cmd-f` | `studio::ToggleFullScreen` | global | Enter or leave full screen (macOS) |
| `f11` | `studio::ToggleFullScreen` | global | Enter or leave full screen (Linux) |
| `cmd-m` | `studio::MinimizeWindow` | global | Minimize the front window (macOS) |
| `cmd-h` | `studio::HideStudio` | global | Hide the studio (macOS) |
| `alt-cmd-h` | `studio::HideOtherApps` | global | Hide other applications (macOS) |
