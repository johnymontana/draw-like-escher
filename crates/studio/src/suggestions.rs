//! Optional practice choices derived from the installed curriculum and local page evidence.
use super::super::Player;
use crate::keymap::{
    AllLessons, DelayedRevisit, NextChoice, OpenEarlierStudy, OpenOriginalStudy, OpenProject,
    OpenSuggested,
};
use crate::player::accessibility::{WindowKeys, heading, status};
use gpui::{prelude::*, *};
use std::{
    collections::{HashMap, HashSet},
    time::{SystemTime, UNIX_EPOCH},
};
use studio_curriculum::{Pack, StepKind};
use studio_library::{
    Attempt, Uuid,
    suggestions::{PracticeMatch, PracticeRoute},
};

struct LessonChoice {
    title: String,
    stages: HashMap<String, usize>,
    first_practice: usize,
    transfer: usize,
}

#[derive(Clone)]
enum Destination {
    Lesson(String, usize),
    Earlier(Uuid),
    Catalog,
}

struct Choices {
    player: WeakEntity<Player>,
    focus: FocusHandle,
    keys: WindowKeys,
    lessons: HashMap<String, LessonChoice>,
    skills: HashMap<String, String>,
    starter: String,
    options: Vec<PracticeMatch>,
    current: usize,
    revisit: Option<Attempt>,
    loading: bool,
    message: String,
}

fn routes(pack: &Pack) -> Vec<PracticeRoute> {
    let mut result = Vec::new();
    for p in &pack.lessons {
        if !p.id.ends_with("-project") {
            continue;
        }
        for prereq in &p.prerequisites {
            if let Some(lesson) = pack.lesson(prereq) {
                let mut seen = HashSet::new();
                for criterion in &lesson.criteria {
                    if seen.insert(&criterion.skill) {
                        result.push(PracticeRoute {
                            project: p.id.clone(),
                            lesson: lesson.id.clone(),
                            skill: criterion.skill.clone(),
                        });
                    }
                }
            }
        }
    }
    result
}

impl Player {
    pub(in crate::player) fn open_practice_choices(&mut self, cx: &mut Context<Self>) {
        let graph = routes(&self.pack);
        let starter = self
            .pack
            .lesson("mug")
            .unwrap_or(&self.pack.lessons[0])
            .id
            .clone();
        let skills = self
            .pack
            .skills
            .iter()
            .map(|s| (s.id.clone(), s.title.clone()))
            .collect();
        let lessons = self
            .pack
            .lessons
            .iter()
            .map(|l| {
                let stages = l
                    .steps
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.kind == StepKind::Practice)
                    .filter_map(|(index, s)| {
                        Some((l.criterion(s.criterion.as_deref()?)?.skill.clone(), index))
                    })
                    .collect();
                let first_practice = l
                    .steps
                    .iter()
                    .position(|s| s.kind == StepKind::Practice)
                    .unwrap_or(0);
                (
                    l.id.clone(),
                    LessonChoice {
                        title: l.title.clone(),
                        stages,
                        first_practice,
                        transfer: l.steps.len(),
                    },
                )
            })
            .collect();
        let parent = cx.entity().downgrade();
        let lib = self.desk.library.clone();
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Choose a practice".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(660.), px(630.)),
                cx,
            ))),
            ..Default::default()
        };
        let result = crate::open_window(cx, options, |window, cx| {
            cx.new(|cx|{
            let focus=cx.focus_handle();focus.focus(window, cx);
            let loading=lib.is_some();
            if let Some(lib)=lib{
                cx.spawn(async move |weak,cx|{
                    let result=lib.practice_matches(graph).await;
                    let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
                    let cutoff=now.saturating_sub(7*24*60*60*1000) as i64;
                    let revisit=lib.practice_revisit(cutoff).await;
                    let _=weak.update(cx,|this:&mut Choices,cx|{
                        this.loading=false;
                        match result{
                            Ok(mut rows)=>{
                                let mut seen=HashSet::new();
                                rows.retain(|row|seen.insert(row.route.lesson.clone()));
                                this.options=rows;
                            }
                            Err(err)=>this.message=format!("Could not look up earlier pages. {}", crate::trouble::plain(&err)),
                        }
                        match revisit{
                            Ok(a)=>this.revisit=a.filter(|a|this.lessons.contains_key(&a.lesson_id)),
                            Err(err)=>this.message=format!("Could not check older studies. {}", crate::trouble::plain(&err)),
                        }
                        cx.notify();
                    });
                }).detach();
            }
            Choices{player:parent,focus,keys:WindowKeys::default(),lessons,skills,starter,loading,options:Vec::new(),current:0,revisit:None,
                message:if loading{String::new()}else{"The local library is unavailable. You can still choose a foundation or another lesson.".into()}}
        })
        });
        if let Err(err) = result {
            self.tool_error = Some(format!(
                "Open practice choices: {}",
                crate::trouble::plain(&err)
            ));
            cx.notify();
        }
    }
}

impl Choices {
    fn open(&self, where_to: Destination, window: &mut Window, cx: &mut Context<Self>) {
        let _ = self.player.update(cx, move |p, cx| {
            match where_to {
                Destination::Lesson(id, stage) => {
                    if let Some(i) = p.pack.lessons.iter().position(|l| l.id == id) {
                        p.desk.screen = None;
                        p.browser = None;
                        p.quiet = false;
                        p.rooms.room = crate::player::shell::Room::Easel;
                        p.lesson = i;
                        p.go_to(stage);
                        p.checkpoint(cx);
                        p.refocus = true;
                    }
                }
                Destination::Earlier(id) => {
                    p.desk.left = None;
                    p.desk.right = Some(id);
                    p.open_sketchbook(cx);
                }
                Destination::Catalog => {
                    p.desk.screen = None;
                    p.show_browser(cx);
                    p.refocus = true;
                }
            }
            cx.notify();
        });
        window.remove_window();
    }

    fn action(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        dest: Destination,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        control(&self.keys, id, label.into(), cx)
            .on_click(cx.listener(move |this, _, window, cx| this.open(dest.clone(), window, cx)))
    }

    fn short_exercise(&self, row: &PracticeMatch) -> Destination {
        let unit = &self.lessons[&row.route.lesson];
        let stage = unit
            .stages
            .get(&row.route.skill)
            .copied()
            .unwrap_or(unit.first_practice);
        Destination::Lesson(row.route.lesson.clone(), stage)
    }

    fn next_choice(&mut self, cx: &mut Context<Self>) {
        self.current = (self.current + 1) % (self.options.len() + 1);
        cx.notify();
    }

    fn go(
        &mut self,
        pick: impl Fn(&Self) -> Option<Destination>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(dest) = pick(self) {
            self.open(dest, window, cx);
        }
    }

    fn choice_actions(&self, el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        el.on_action(cx.listener(|this, _: &NextChoice, _, cx| this.next_choice(cx)))
            .on_action(cx.listener(|this, _: &AllLessons, window, cx| {
                this.go(|_| Some(Destination::Catalog), window, cx)
            }))
            .on_action(cx.listener(|this, _: &OpenSuggested, window, cx| {
                this.go(
                    |this| {
                        (!this.loading).then(|| {
                            this.options
                                .get(this.current)
                                .map(|r| this.short_exercise(r))
                                .unwrap_or_else(|| Destination::Lesson(this.starter.clone(), 0))
                        })
                    },
                    window,
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &OpenProject, window, cx| {
                this.go(
                    |this| {
                        let row = this.options.get(this.current)?;
                        Some(Destination::Lesson(row.route.project.clone(), 0))
                    },
                    window,
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &OpenEarlierStudy, window, cx| {
                this.go(
                    |this| {
                        Some(Destination::Earlier(
                            this.options.get(this.current)?.earlier.id,
                        ))
                    },
                    window,
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &DelayedRevisit, window, cx| {
                this.go(
                    |this| {
                        this.revisit.as_ref().map(|a| {
                            Destination::Lesson(
                                a.lesson_id.clone(),
                                this.lessons[&a.lesson_id].transfer,
                            )
                        })
                    },
                    window,
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &OpenOriginalStudy, window, cx| {
                this.go(
                    |this| this.revisit.as_ref().map(|a| Destination::Earlier(a.id)),
                    window,
                    cx,
                )
            }))
    }

    fn body(&self, cx: &mut Context<Self>) -> Div {
        let base = div().flex().flex_col().gap(crate::theme::GAP_BLOCK);
        if self.loading {
            return base.child("Looking through your local sketchbook…");
        }
        let Some(found) = self.options.get(self.current) else {
            return base.child(div().text_xl().child(self.lessons[&self.starter].title.clone()))
                .child("Start with a short drawing from life. Keep the first sketch so you can compare it with your revision.")
                .child(self.action("foundation","Open foundation",Destination::Lesson(self.starter.clone(),0),cx));
        };
        let target = &self.lessons[&found.route.lesson];
        let project = &self.lessons[&found.route.project];
        let skill = &self.skills[&found.route.skill];
        let earlier = &found.earlier;
        let page = earlier
            .paper_page
            .as_ref()
            .map(|s| format!(" · {s}"))
            .unwrap_or_default();
        base.child(div().text_xl().child(target.title.clone()))
            .child(format!("Your study “{}{page}” records {}. This exercise uses the same skill in preparation for “{}”.",earlier.caption,skill.to_lowercase(),project.title))
            .child(div().border_l_2().border_color(rgb(crate::theme::QUOTE_BAR_STUDY)).pl(crate::theme::INDENT).child(earlier.judgment.observation.clone()))
            .child(self.action("earlier","Open earlier study",Destination::Earlier(earlier.id),cx))
            .child(self.action("short-drill","Try the short exercise",self.short_exercise(found),cx))
            .child(self.action("related-project","Open the project",Destination::Lesson(found.route.project.clone(),0),cx))
    }
}

fn control(
    keys: &WindowKeys,
    id: &'static str,
    label: SharedString,
    cx: &mut App,
) -> Stateful<Div> {
    keys.control(id, label.clone(), cx)
        .border_1()
        .border_color(rgb(crate::theme::BORDER_SUGGESTIONS_CONTROL))
        .rounded(crate::theme::RADIUS_CONTROL)
        .px(crate::theme::CONTROL_PAD_X)
        .py(crate::theme::CONTROL_PAD_Y)
        .text_sm()
        .cursor_pointer()
        .child(label)
}

impl Render for Choices {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = self
            .keys
            .frame("practice-choices", &self.focus, Some("Choices"))
            .size_full()
            .bg(rgb(crate::theme::SURFACE))
            .text_color(rgb(crate::theme::TEXT_SUGGESTIONS))
            .p(crate::theme::WINDOW_PAD)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_SECTION)
            .map(|el| self.choice_actions(el, cx))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        heading("practice-title", 1, "Choose a practice")
                            .font_family(crate::theme::DISPLAY_FAMILY)
                            .text_3xl(),
                    )
                    .child(
                        control(&self.keys, "return", "Return".into(), cx)
                            .on_click(|_, w, _| w.remove_window()),
                    ),
            )
            .child(self.body(cx));
        if !self.options.is_empty() {
            content = content.child(
                control(&self.keys, "skip", "Show another choice".into(), cx).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.current = (this.current + 1) % (this.options.len() + 1);
                        cx.notify();
                    }),
                ),
            );
        }
        if let Some(older) = &self.revisit {
            let lesson = &self.lessons[&older.lesson_id];
            content=content.child(div().border_t_1().border_color(rgb(crate::theme::RULE_SUGGESTIONS)).pt(crate::theme::SECTION_SPACE).flex().flex_col().gap(crate::theme::GAP_TIGHT)
                .child(format!("Revisit “{}” after a week or more. Try the current independent prompt, then compare with that page.",older.caption))
                .child(self.action("delayed","Try a delayed revisit",Destination::Lesson(older.lesson_id.clone(),lesson.transfer),cx))
                .child(self.action("old-page","Open the original study",Destination::Earlier(older.id),cx)));
        }
        if !self.message.is_empty() {
            content = content.child(status("practice-message", self.message.clone()));
        }
        content.child(self.action("all-lessons", "Choose any lesson", Destination::Catalog, cx))
    }
}
