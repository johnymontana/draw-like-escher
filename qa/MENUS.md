# Menu bar

<!-- Generated from crates/studio/src/menus.rs. Regenerate with:
     UPDATE_MENU_TABLE=1 cargo test --locked --offline -p drawing-studio menu_table -->

Every named action in `crates/studio/src/keymap.rs` appears in exactly one menu, with the shortcut shown below. macOS uses the native menu bar; Linux shows the same menus in a bar inside the main window (the studio's `MenuBar`, with gpui-component's popup menus). The two differ only where the platforms' conventions do: macOS has the application menu (Hide, Quit) and a Window menu, and full screen is Control–Command–F; on Linux, Quit ends the File menu and full screen is F11.

A menu item shows one shortcut. Some letters mean different things in places that never coincide: E opens skill evidence on the desk, a worked example in the catalog and an earlier study among practice choices; P opens the portfolio, the first prerequisite and a project; C reviews the drawing on the lesson and copies terrain profiles. Each of those actions is its own item, and the menus follow the key contexts (Go, Lesson, Catalog, Tools, Practice), so a shared letter appears once per menu and never twice in one menu. Choosing an item acts on the window in front; items whose window is not in front are disabled on macOS.

The in-window bar works without a pointer, as menu bars do on Linux desktops. F10 opens the first menu with its first item highlighted, and F10 again closes it. Alt with a menu's first letter opens that menu; the letters are underlined while Alt is held or a menu is open (on the Linux layout: File, View, Go, Lesson, Catalog, Tools, Practice, Help; the macOS test layout adds Drawing Studio and Window). Up and Down move through the items and wrap at either end, Right enters a submenu and Left leaves it, and from an item without a submenu Left and Right open the neighbouring menu. Enter runs the highlighted item where focus was before the menu opened; Escape closes the menu and gives focus back there. The bar is a named menu bar for assistive technology, each title a named menu item that reports whether it is open and its Alt shortcut, and each open menu a named menu. These keys work the bar itself, so no menu lists them; `qa/KEYBOARD_ACTIONS.md` does.

On December 4, 2026 the Linux x86-64 Wayland check opened File with F10 and activated its first item with Enter to reach Record your drawing. Alt+C and Alt+T opened the Catalog and Tools menus with their Linux shortcuts. File was also inspected in dim and high contrast. To repeat the first-item regression check, run the Wayland smoke command in the README with the inputs `f10 wait enter wait 'expect=Record your drawing'`. It exits with an error and captures the rendered frame if Enter fails to open the record form.

## macOS

| Menu | Item | Shortcut | Keys | Action |
| --- | --- | --- | --- | --- |
| Drawing Studio | Hide Drawing Studio | ⌘H | `cmd-h` | `studio::HideStudio` |
| Drawing Studio | Hide Others | ⌥⌘H | `alt-cmd-h` | `studio::HideOtherApps` |
| Drawing Studio | Show All |  |  | `studio::ShowAllApps` |
| Drawing Studio | Quit Drawing Studio | ⌘Q | `secondary-q` | `studio::QuitStudio` |
| File | Record Drawing… | S | `s` | `studio::Record` |
| File | Save Drawing | ⌘↩ | `cmd-enter` | `studio::SaveDrawing` |
| File | Print Exercise Card… | K | `k` | `studio::PrintExercise` |
| File | Print Lesson Packet… | ⇧K | `shift-k` | `studio::PrintLessonPacket` |
| File | Print Warm-up Drill Sheet… |  |  | `studio::PrintDrillSheet` |
| File | Back Up or Restore Sketchbook… |  |  | `studio::SketchbookArchives` |
| File | Close Window | ⌘W | `secondary-w` | `studio::CloseWindow` |
| View | Display Settings… | F2 | `f2` | `studio::DisplayControls` |
| View | Larger Text | ⌘= | `cmd-=` | `studio::LargerText` |
| View | Smaller Text | ⌘- | `cmd--` | `studio::SmallerText` |
| View | Default Text Size | ⌘0 | `cmd-0` | `studio::DefaultText` |
| View | Reference View | R | `r` | `studio::ReferenceView` |
| View | Across the Desk | F8 | `f8` | `studio::AcrossDesk` |
| View | Technique Library | F6 | `f6` | `studio::TechniqueLibrary` |
| View | Scroll Up a Page | Page Up | `pageup` | `studio::ScrollPageUp` |
| View | Scroll Down a Page | Page Down | `pagedown` | `studio::ScrollPageDown` |
| View › Demonstration | Go to Demonstration | D | `d` | `studio::FocusDemonstration` |
| View › Demonstration | Play or Pause | Space | `space` | `studio::DemoPlayPause` |
| View › Demonstration | Previous Stroke | ← | `left` | `studio::DemoPreviousStroke` |
| View › Demonstration | Next Stroke | → | `right` | `studio::DemoNextStroke` |
| View › Demonstration | Scrub Back | ⇧← | `shift-left` | `studio::DemoBack` |
| View › Demonstration | Scrub Forward | ⇧→ | `shift-right` | `studio::DemoForward` |
| View › Demonstration | Go to Start | ↖ | `home` | `studio::DemoStart` |
| View › Demonstration | Go to End | ↘ | `end` | `studio::DemoEnd` |
| View › Demonstration | Faster | ↑ | `up` | `studio::DemoFaster` |
| View › Demonstration | Slower | ↓ | `down` | `studio::DemoSlower` |
| Go | Desk | ⌘1 | `cmd-1` | `studio::ShowDesk` |
| Go | Easel | ⌘2 | `cmd-2` | `studio::ShowEasel` |
| Go | Sketchbook Room | ⌘3 | `cmd-3` | `studio::ShowFlatFile` |
| Go | Bench | ⌘4 | `cmd-4` | `studio::ShowBench` |
| Go | Room Above on the Rail | ↑ | `up` | `studio::RailPrevious` |
| Go | Room Below on the Rail | ↓ | `down` | `studio::RailNext` |
| Go | All Lessons | L | `l` | `studio::AllLessons` |
| Go | Sketchbook | B | `b` | `studio::OpenSketchbook` |
| Go | Portfolio | P | `p` | `studio::OpenPortfolio` |
| Go | Skill Evidence | E | `e` | `studio::OpenEvidence` |
| Go | Back | ⎋ | `escape` | `studio::Dismiss` |
| Go | Next Control | ⇥ | `tab` | `studio::FocusNext` |
| Go | Previous Control | ⇧⇥ | `shift-tab` | `studio::FocusPrevious` |
| Lesson | Previous Step | ← | `left` | `studio::PreviousStage` |
| Lesson | Next Step | → | `right` | `studio::NextStage` |
| Lesson | Previous Stage of Example | ⇧Space | `shift-space` | `studio::PreviousExampleStage` |
| Lesson | Next Stage of Example | Space | `space` | `studio::NextExampleStage` |
| Lesson | Hide or Show Example | H | `h` | `studio::ToggleExample` |
| Lesson | Zoom Example In | = | `=` | `studio::ZoomIn` |
| Lesson | Zoom Example Out | - | `-` | `studio::ZoomOut` |
| Lesson | Lessons Using This Skill | G | `g` | `studio::UseThisSkill` |
| Lesson | Measure a Proportion… | V | `v` | `studio::ComparisonGuides` |
| Lesson | Review This Drawing… | C | `c` | `studio::ReviewDrawing` |
| Lesson | Terrain Profile or Tile Preview… | T | `t` | `studio::LessonTool` |
| Lesson | Hide or Show Studio Clock | M | `m` | `studio::ToggleClock` |
| Lesson | Pause or Resume Studio Clock | W | `w` | `studio::PauseClock` |
| Lesson | Add a Minute to Studio Clock | X | `x` | `studio::ExtendClock` |
| Catalog | Previous Lesson | ↑ | `up` | `studio::SelectPrevious` |
| Catalog | Next Lesson | ↓ | `down` | `studio::SelectNext` |
| Catalog | Open Lesson | ↩ | `enter` | `studio::OpenLesson` |
| Catalog | Independent Prompt | I | `i` | `studio::IndependentPrompt` |
| Catalog | Worked Example | E | `e` | `studio::WorkedExample` |
| Catalog › Follow Prerequisite | Prerequisite 1 | P | `p` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 2 | 2 | `2` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 3 | 3 | `3` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 4 | 4 | `4` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 5 | 5 | `5` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 6 | 6 | `6` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 7 | 7 | `7` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 8 | 8 | `8` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 9 | 9 | `9` | `studio::FollowPrerequisite` |
| Catalog | Previous Selection | ⌫ | `backspace` | `studio::PreviousSelection` |
| Tools › Move Cursor | Left | ← | `left` | `studio::MoveCursor` |
| Tools › Move Cursor | Right | → | `right` | `studio::MoveCursor` |
| Tools › Move Cursor | Up | ↑ | `up` | `studio::MoveCursor` |
| Tools › Move Cursor | Down | ↓ | `down` | `studio::MoveCursor` |
| Tools › Move Cursor | Four steps left | ⇧← | `shift-left` | `studio::MoveCursor` |
| Tools › Move Cursor | Four steps right | ⇧→ | `shift-right` | `studio::MoveCursor` |
| Tools › Move Cursor | Four steps up | ⇧↑ | `shift-up` | `studio::MoveCursor` |
| Tools › Move Cursor | Four steps down | ⇧↓ | `shift-down` | `studio::MoveCursor` |
| Tools | Mark Point | Space | `space` | `studio::MarkPoint` |
| Tools | Undo Mark | ⌫ | `backspace` | `studio::UndoMark` |
| Tools | Check | ↩ | `enter` | `studio::CheckWork` |
| Tools › Predict | AC Is Shorter | 1 | `1` | `studio::Predict` |
| Tools › Predict | About Equal | 2 | `2` | `studio::Predict` |
| Tools › Predict | AC Is Longer | 3 | `3` | `studio::Predict` |
| Tools | Repeat Unaided | H | `h` | `studio::RepeatUnaided` |
| Tools | Change Zoom | Z | `z` | `studio::ToggleZoom` |
| Tools | Next Light Table View | M | `m` | `studio::CycleComparison` |
| Tools | Start Again | N | `n` | `studio::StartAgain` |
| Tools | West–East Example Path | W | `w` | `studio::WestEast` |
| Tools | Copy Recorded Profiles | C | `c` | `studio::CopyProfiles` |
| Practice | Follow-along Warm-up | F9 | `f9` | `studio::FollowAlong` |
| Practice | Show Another Choice | ↓ | `down` | `studio::NextChoice` |
| Practice | Open Suggestion | T | `t` | `studio::OpenSuggested` |
| Practice | Open Project | P | `p` | `studio::OpenProject` |
| Practice | Open Earlier Study | E | `e` | `studio::OpenEarlierStudy` |
| Practice | Try a Delayed Revisit | D | `d` | `studio::DelayedRevisit` |
| Practice | Open Original Study | O | `o` | `studio::OpenOriginalStudy` |
| Window | Minimize | ⌘M | `cmd-m` | `studio::MinimizeWindow` |
| Help | Drawing Help | F5 | `f5` | `studio::DrawingHelp` |
| Help | Keyboard Shortcuts |  |  | `studio::KeyboardShortcuts` |
| Help | Reading View | F1 | `f1` | `studio::ReadingView` |
| Help | Show Keycaps | ? | `?` | `studio::ShowKeycaps` |

## Linux

| Menu | Item | Shortcut | Keys | Action |
| --- | --- | --- | --- | --- |
| File | Record Drawing… | S | `s` | `studio::Record` |
| File | Save Drawing | Ctrl+Enter | `ctrl-enter` | `studio::SaveDrawing` |
| File | Print Exercise Card… | K | `k` | `studio::PrintExercise` |
| File | Print Lesson Packet… | Shift+K | `shift-k` | `studio::PrintLessonPacket` |
| File | Print Warm-up Drill Sheet… |  |  | `studio::PrintDrillSheet` |
| File | Back Up or Restore Sketchbook… |  |  | `studio::SketchbookArchives` |
| File | Close Window | Ctrl+W | `secondary-w` | `studio::CloseWindow` |
| File | Quit | Ctrl+Q | `secondary-q` | `studio::QuitStudio` |
| View | Display Settings… | F2 | `f2` | `studio::DisplayControls` |
| View | Larger Text | Ctrl+= | `ctrl-=` | `studio::LargerText` |
| View | Smaller Text | Ctrl+- | `ctrl--` | `studio::SmallerText` |
| View | Default Text Size | Ctrl+0 | `ctrl-0` | `studio::DefaultText` |
| View | Reference View | R | `r` | `studio::ReferenceView` |
| View | Across the Desk | F8 | `f8` | `studio::AcrossDesk` |
| View | Technique Library | F6 | `f6` | `studio::TechniqueLibrary` |
| View | Scroll Up a Page | Page Up | `pageup` | `studio::ScrollPageUp` |
| View | Scroll Down a Page | Page Down | `pagedown` | `studio::ScrollPageDown` |
| View › Demonstration | Go to Demonstration | D | `d` | `studio::FocusDemonstration` |
| View › Demonstration | Play or Pause | Space | `space` | `studio::DemoPlayPause` |
| View › Demonstration | Previous Stroke | Left | `left` | `studio::DemoPreviousStroke` |
| View › Demonstration | Next Stroke | Right | `right` | `studio::DemoNextStroke` |
| View › Demonstration | Scrub Back | Shift+Left | `shift-left` | `studio::DemoBack` |
| View › Demonstration | Scrub Forward | Shift+Right | `shift-right` | `studio::DemoForward` |
| View › Demonstration | Go to Start | Home | `home` | `studio::DemoStart` |
| View › Demonstration | Go to End | End | `end` | `studio::DemoEnd` |
| View › Demonstration | Faster | Up | `up` | `studio::DemoFaster` |
| View › Demonstration | Slower | Down | `down` | `studio::DemoSlower` |
| View | Full Screen | F11 | `f11` | `studio::ToggleFullScreen` |
| Go | Desk | Ctrl+1 | `ctrl-1` | `studio::ShowDesk` |
| Go | Easel | Ctrl+2 | `ctrl-2` | `studio::ShowEasel` |
| Go | Sketchbook Room | Ctrl+3 | `ctrl-3` | `studio::ShowFlatFile` |
| Go | Bench | Ctrl+4 | `ctrl-4` | `studio::ShowBench` |
| Go | Room Above on the Rail | Up | `up` | `studio::RailPrevious` |
| Go | Room Below on the Rail | Down | `down` | `studio::RailNext` |
| Go | All Lessons | L | `l` | `studio::AllLessons` |
| Go | Sketchbook | B | `b` | `studio::OpenSketchbook` |
| Go | Portfolio | P | `p` | `studio::OpenPortfolio` |
| Go | Skill Evidence | E | `e` | `studio::OpenEvidence` |
| Go | Back | Esc | `escape` | `studio::Dismiss` |
| Go | Next Control | Tab | `tab` | `studio::FocusNext` |
| Go | Previous Control | Shift+Tab | `shift-tab` | `studio::FocusPrevious` |
| Lesson | Previous Step | Left | `left` | `studio::PreviousStage` |
| Lesson | Next Step | Right | `right` | `studio::NextStage` |
| Lesson | Previous Stage of Example | Shift+Space | `shift-space` | `studio::PreviousExampleStage` |
| Lesson | Next Stage of Example | Space | `space` | `studio::NextExampleStage` |
| Lesson | Hide or Show Example | H | `h` | `studio::ToggleExample` |
| Lesson | Zoom Example In | = | `=` | `studio::ZoomIn` |
| Lesson | Zoom Example Out | - | `-` | `studio::ZoomOut` |
| Lesson | Lessons Using This Skill | G | `g` | `studio::UseThisSkill` |
| Lesson | Measure a Proportion… | V | `v` | `studio::ComparisonGuides` |
| Lesson | Review This Drawing… | C | `c` | `studio::ReviewDrawing` |
| Lesson | Terrain Profile or Tile Preview… | T | `t` | `studio::LessonTool` |
| Lesson | Hide or Show Studio Clock | M | `m` | `studio::ToggleClock` |
| Lesson | Pause or Resume Studio Clock | W | `w` | `studio::PauseClock` |
| Lesson | Add a Minute to Studio Clock | X | `x` | `studio::ExtendClock` |
| Catalog | Previous Lesson | Up | `up` | `studio::SelectPrevious` |
| Catalog | Next Lesson | Down | `down` | `studio::SelectNext` |
| Catalog | Open Lesson | Enter | `enter` | `studio::OpenLesson` |
| Catalog | Independent Prompt | I | `i` | `studio::IndependentPrompt` |
| Catalog | Worked Example | E | `e` | `studio::WorkedExample` |
| Catalog › Follow Prerequisite | Prerequisite 1 | P | `p` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 2 | 2 | `2` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 3 | 3 | `3` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 4 | 4 | `4` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 5 | 5 | `5` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 6 | 6 | `6` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 7 | 7 | `7` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 8 | 8 | `8` | `studio::FollowPrerequisite` |
| Catalog › Follow Prerequisite | Prerequisite 9 | 9 | `9` | `studio::FollowPrerequisite` |
| Catalog | Previous Selection | Backspace | `backspace` | `studio::PreviousSelection` |
| Tools › Move Cursor | Left | Left | `left` | `studio::MoveCursor` |
| Tools › Move Cursor | Right | Right | `right` | `studio::MoveCursor` |
| Tools › Move Cursor | Up | Up | `up` | `studio::MoveCursor` |
| Tools › Move Cursor | Down | Down | `down` | `studio::MoveCursor` |
| Tools › Move Cursor | Four steps left | Shift+Left | `shift-left` | `studio::MoveCursor` |
| Tools › Move Cursor | Four steps right | Shift+Right | `shift-right` | `studio::MoveCursor` |
| Tools › Move Cursor | Four steps up | Shift+Up | `shift-up` | `studio::MoveCursor` |
| Tools › Move Cursor | Four steps down | Shift+Down | `shift-down` | `studio::MoveCursor` |
| Tools | Mark Point | Space | `space` | `studio::MarkPoint` |
| Tools | Undo Mark | Backspace | `backspace` | `studio::UndoMark` |
| Tools | Check | Enter | `enter` | `studio::CheckWork` |
| Tools › Predict | AC Is Shorter | 1 | `1` | `studio::Predict` |
| Tools › Predict | About Equal | 2 | `2` | `studio::Predict` |
| Tools › Predict | AC Is Longer | 3 | `3` | `studio::Predict` |
| Tools | Repeat Unaided | H | `h` | `studio::RepeatUnaided` |
| Tools | Change Zoom | Z | `z` | `studio::ToggleZoom` |
| Tools | Next Light Table View | M | `m` | `studio::CycleComparison` |
| Tools | Start Again | N | `n` | `studio::StartAgain` |
| Tools | West–East Example Path | W | `w` | `studio::WestEast` |
| Tools | Copy Recorded Profiles | C | `c` | `studio::CopyProfiles` |
| Practice | Follow-along Warm-up | F9 | `f9` | `studio::FollowAlong` |
| Practice | Show Another Choice | Down | `down` | `studio::NextChoice` |
| Practice | Open Suggestion | T | `t` | `studio::OpenSuggested` |
| Practice | Open Project | P | `p` | `studio::OpenProject` |
| Practice | Open Earlier Study | E | `e` | `studio::OpenEarlierStudy` |
| Practice | Try a Delayed Revisit | D | `d` | `studio::DelayedRevisit` |
| Practice | Open Original Study | O | `o` | `studio::OpenOriginalStudy` |
| Help | Drawing Help | F5 | `f5` | `studio::DrawingHelp` |
| Help | Keyboard Shortcuts |  |  | `studio::KeyboardShortcuts` |
| Help | Reading View | F1 | `f1` | `studio::ReadingView` |
| Help | Show Keycaps | ? | `?` | `studio::ShowKeycaps` |

