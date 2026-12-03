//! Trace and measure the contours of the hill used in the paper lesson.
use crate::keymap::{CheckWork, CopyProfiles, MarkPoint, MoveCursor, Record, StartAgain, WestEast};
use crate::player::accessibility::WindowKeys;
use gpui::{prelude::*, *};
use std::{cell::Cell, f64::consts::TAU, rc::Rc};

const INK: u32 = crate::theme::TEXT_TOOL;
const PAPER: u32 = crate::theme::SURFACE;
const GREEN: u32 = crate::theme::TERRAIN_ROUTE;
const RUST: u32 = crate::theme::TERRAIN_END;
const CONTOURS: [(f64, f64, f64, i32); 5] = [
    // Center x, horizontal radius, vertical radius, surveyed elevation.
    (390., 280., 124., 100),
    (430., 200., 93., 110),
    (470., 120., 65., 120),
    (500., 60., 39., 130),
    (515., 20., 15., 140),
];
const CENTER_Y: f64 = 218.;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Site(f64, f64);

impl Site {
    fn distance(self, other: Self) -> f64 {
        (self.0 - other.0).hypot(self.1 - other.1)
    }
    fn along(self, end: Self, fraction: f64) -> Self {
        Self(
            self.0 + (end.0 - self.0) * fraction,
            self.1 + (end.1 - self.1) * fraction,
        )
    }
}

#[derive(Clone, Debug)]
struct Crossing {
    site: Site,
    distance: f64,
    height: i32,
}

#[derive(Clone)]
struct Profile {
    start: Site,
    end: Site,
    points: Vec<Crossing>,
}

impl Profile {
    fn measure(start: Site, end: Site) -> Self {
        let dx = end.0 - start.0;
        let dy = end.1 - start.1;
        let length = start.distance(end);
        let mut points = Vec::new();
        if length >= 1. {
            for &(cx, rx, ry, height) in &CONTOURS {
                // Intersect the finite transect with the ellipse in unit-circle coordinates.
                let (x, y) = ((start.0 - cx) / rx, (start.1 - CENTER_Y) / ry);
                let (u, v) = (dx / rx, dy / ry);
                let a = u * u + v * v;
                let b = x * u + y * v;
                let disc = b * b - a * (x * x + y * y - 1.);
                if disc < -1e-10 {
                    continue;
                }
                let spread = disc.max(0.).sqrt();
                let roots = [(-b - spread) / a, (-b + spread) / a];
                for (index, t) in roots.into_iter().enumerate() {
                    if index == 1 && spread < 1e-7 {
                        continue;
                    }
                    if (-1e-9..=1. + 1e-9).contains(&t) {
                        let t = t.clamp(0., 1.);
                        points.push(Crossing {
                            site: start.along(end, t),
                            distance: t * length,
                            height,
                        });
                    }
                }
            }
            // The known spot height can be used only on a transect passing through it.
            let summit = Site(515., CENTER_Y);
            let t = ((summit.0 - start.0) * dx + (summit.1 - start.1) * dy) / (length * length);
            if (0.0..=1.).contains(&t) && start.along(end, t).distance(summit) < 1e-6 {
                points.push(Crossing {
                    site: summit,
                    distance: t * length,
                    height: 145,
                });
            }
        }
        points.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        Self { start, end, points }
    }

    fn summary(&self) -> String {
        // Compare two complete flanks over the same elevation interval.
        let paired: Vec<_> = CONTOURS
            .iter()
            .filter_map(|&(_, _, _, h)| {
                let mut at_height = self.points.iter().filter(|p| p.height == h);
                Some((h, at_height.next()?.distance, at_height.next()?.distance))
            })
            .collect();
        if let (Some(&(low, left_low, right_low)), Some(&(high, left_high, right_high))) =
            (paired.first(), paired.last())
            && low < high
        {
            let a = left_high - left_low;
            let b = right_low - right_high;
            let side = if (a - b).abs() < 1. {
                "The two flanks are equally steep over this interval."
            } else if a < b {
                "The start-side flank is steeper."
            } else {
                "The end-side flank is steeper."
            };
            format!(
                "{low}–{high} m spans {a:.1} map units on the start side and {b:.1} on the end side. {side}"
            )
        } else {
            "A two-flank comparison needs two elevations crossed on both sides. Try a path across the hill.".into()
        }
    }

    fn reading(&self) -> String {
        self.points
            .iter()
            .map(|p| format!("{:.0} → {} m", p.distance, p.height))
            .collect::<Vec<_>>()
            .join("   ·   ")
    }

    fn report(&self) -> String {
        format!(
            "From ({:.0}, {:.0}) to ({:.0}, {:.0}). Distance on map → elevation: {}. {}",
            self.start.0,
            self.start.1,
            self.end.0,
            self.end.1,
            self.reading(),
            self.summary()
        )
    }
}

#[derive(Clone, Copy)]
struct PlanFrame {
    origin: Point<Pixels>,
    scale: f64,
}
impl PlanFrame {
    fn new(bounds: Bounds<Pixels>) -> Self {
        let w = f64::from(f32::from(bounds.size.width));
        let h = f64::from(f32::from(bounds.size.height));
        let scale = (w / 720.).min(h / 310.).max(0.001);
        Self {
            origin: point(
                bounds.center().x - px((390. * scale) as f32),
                bounds.center().y - px((CENTER_Y * scale) as f32),
            ),
            scale,
        }
    }
    fn screen(self, p: Site) -> Point<Pixels> {
        point(
            self.origin.x + px((p.0 * self.scale) as f32),
            self.origin.y + px((p.1 * self.scale) as f32),
        )
    }
    fn site(self, p: Point<Pixels>) -> Site {
        Site(
            f64::from(f32::from(p.x - self.origin.x)) / self.scale,
            f64::from(f32::from(p.y - self.origin.y)) / self.scale,
        )
    }
}

fn line(
    window: &mut Window,
    points: impl IntoIterator<Item = Point<Pixels>>,
    color: u32,
    width: f32,
) {
    let mut iter = points.into_iter();
    if let Some(first) = iter.next() {
        let mut path = PathBuilder::stroke(px(width));
        path.move_to(first);
        for p in iter {
            path.line_to(p)
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, rgb(color))
        }
    }
}

fn cross(window: &mut Window, p: Point<Pixels>, size: f32, color: u32) {
    let across = point(px(size), px(0.));
    let down = point(px(0.), px(size));
    line(window, [p - across, p + across], color, 2.);
    line(window, [p - down, p + down], color, 2.);
}

// Marks that differ by shape as well as colour (I-state-contrast): a ring for the start, a
// square for the end, filled dots for the learner's ticks and diagonal crosses for the other
// crossings. A dot shows whichever way the transect and the contour run, where an upright
// cross hid its arms along them. The keyboard cursor is a 3 px cross over a light halo.

fn ring(window: &mut Window, p: Point<Pixels>, radius: f32, color: u32) {
    let at = |i: i32| {
        let a = i as f32 * std::f32::consts::TAU / 24.;
        p + point(px(radius * a.cos()), px(radius * a.sin()))
    };
    line(window, (0..=25).map(at), color, 2.);
}

fn dot(window: &mut Window, p: Point<Pixels>, radius: f32, color: u32) {
    let mut path = PathBuilder::fill();
    path.move_to(p + point(px(radius), px(0.)));
    for i in 1..24 {
        let a = i as f32 * std::f32::consts::TAU / 24.;
        path.line_to(p + point(px(radius * a.cos()), px(radius * a.sin())));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, rgb(color))
    }
}

fn square(window: &mut Window, p: Point<Pixels>, half: f32, color: u32) {
    let corner = |x: f32, y: f32| p + point(px(x * half), px(y * half));
    let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.), (-1., -1.), (1., -1.)];
    line(window, corners.map(|(x, y)| corner(x, y)), color, 2.);
}

fn diagonal_cross(window: &mut Window, p: Point<Pixels>, size: f32, color: u32) {
    let (a, b) = (point(px(size), px(size)), point(px(size), px(-size)));
    line(window, [p - a, p + a], color, 2.);
    line(window, [p - b, p + b], color, 2.);
}

fn cursor_cross(window: &mut Window, p: Point<Pixels>, size: f32, color: u32) {
    let stroke = crate::theme::CURSOR_STROKE;
    let halo = stroke + 2. * crate::theme::CURSOR_HALO_WIDTH;
    let strokes = [(halo, size + 1.5, crate::theme::FOCUS_HALO), (stroke, size, color)];
    for (width, reach, color) in strokes {
        let across = point(px(reach), px(0.));
        let down = point(px(0.), px(reach));
        line(window, [p - across, p + across], color, width);
        line(window, [p - down, p + down], color, width);
    }
}

#[derive(Default)]
struct TerrainRecords(Vec<Profile>);
impl Global for TerrainRecords {}

pub fn open(cx: &mut App) -> anyhow::Result<()> {
    if !cx.has_global::<TerrainRecords>() {
        cx.set_global(TerrainRecords::default())
    }
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("Terrain profile".into()),
            ..Default::default()
        }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(850.), px(790.)),
            cx,
        ))),
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        cx.new(|cx| {
            let focus = cx.focus_handle();
            focus.focus(window);
            let mut terrain = Terrain {
                focus,
                keys: WindowKeys::default(),
                frame: Rc::new(Cell::new(None)),
                cursor: Site(100., 218.),
                start: None,
                profile: None,
                ticks: vec![],
                checked: false,
                message: String::new(),
                saved: cx.global::<TerrainRecords>().0.clone(),
            };
            terrain.example();
            terrain
        })
    })?;
    Ok(())
}

struct Terrain {
    focus: FocusHandle,
    keys: WindowKeys,
    frame: Rc<Cell<Option<PlanFrame>>>,
    cursor: Site,
    start: Option<Site>,
    profile: Option<Profile>,
    ticks: Vec<usize>,
    checked: bool,
    message: String,
    saved: Vec<Profile>,
}

impl Terrain {
    fn example(&mut self) {
        self.start = Some(Site(90., CENTER_Y));
        self.profile = Some(Profile::measure(Site(90., CENTER_Y), Site(690., CENTER_Y)));
        self.ticks.clear();
        self.checked = false;
        self.message="West → east. Place ticks where the transect crosses a contour. The small cross at the summit is a surveyed 145 m spot height.".into();
    }
    fn new_path(&mut self) {
        self.start = None;
        self.profile = None;
        self.ticks.clear();
        self.checked = false;
        self.message = "Place the start, then the end of a new transect across the hill.".into();
    }
    fn mark(&mut self, site: Site) {
        let Some(start) = self.start else {
            self.start = Some(site);
            self.message = "Now mark the end of your transect.".into();
            return;
        };
        let Some(profile) = &self.profile else {
            if start.distance(site) < 5. {
                self.message = "Choose an end farther from the start.".into();
                return;
            }
            let profile = Profile::measure(start, site);
            self.message = if profile.points.is_empty() {
                "This path misses the hill. Start a new path across one or more contour lines."
            } else {
                "Place a pencil tick at each crossing, then check the ordered elevations."
            }
            .into();
            self.profile = Some(profile);
            return;
        };
        let closest = profile
            .points
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.site.distance(site).total_cmp(&b.site.distance(site)));
        if let Some((i, p)) = closest
            && p.site.distance(site) <= 12.
        {
            if self.ticks.contains(&i) {
                self.ticks.retain(|v| *v != i)
            } else {
                self.ticks.push(i)
            }
            self.checked = false;
            self.message = format!(
                "{} of {} survey marks selected. This point is {} m.",
                self.ticks.len(),
                profile.points.len(),
                p.height
            );
        } else {
            self.message = "Place your mark on a contour where it meets your chosen line.".into()
        }
    }
    fn check(&mut self) {
        if let Some(p) = &self.profile
            && !p.points.is_empty()
        {
            self.checked = true;
            self.message = format!(
                "{} of {} survey marks placed. Green dots are yours. Rust diagonal crosses show the others. {}",
                self.ticks.len(),
                p.points.len(),
                p.summary()
            );
        }
    }
    fn keep(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self
            .profile
            .as_ref()
            .filter(|p| self.checked && !p.points.is_empty())
        else {
            self.message = "Check a profile before adding it to the comparison.".into();
            return;
        };
        self.saved = cx.global::<TerrainRecords>().0.clone();
        if self
            .saved
            .iter()
            .any(|s| s.start == p.start && s.end == p.end)
        {
            self.message =
                "This path is already recorded. Use New path for a different transect.".into();
            return;
        }
        if self.saved.len() == 2 {
            self.saved.remove(0);
        }
        self.saved.push(p.clone());
        cx.global_mut::<TerrainRecords>().0 = self.saved.clone();
        self.message = format!(
            "Recorded path {}. The two most recent paths stay in this studio session. Copy them for your paper record.",
            self.saved.len()
        );
    }
    fn copy(&mut self, cx: &mut Context<Self>) {
        if self.saved.is_empty() {
            self.message = "Record a checked path first.".into();
            return;
        }
        let report = self
            .saved
            .iter()
            .enumerate()
            .map(|(i, p)| format!("Path {}. {}", i + 1, p.report()))
            .collect::<Vec<_>>()
            .join("\n");
        cx.write_to_clipboard(ClipboardItem::new_string(report));
        self.message = "Copied recorded profiles, crossings and slope comparisons.".into();
    }

    fn plan(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.frame.clone();
        let start = self.start;
        let cursor = self.cursor;
        let profile = self.profile.clone();
        let ticks = self.ticks.clone();
        let checked = self.checked;
        let plan = canvas(
            move |bounds, _, _| frame.set(Some(PlanFrame::new(bounds))),
            move |bounds, _, win, _| {
                let f = PlanFrame::new(bounds);
                for &(cx, rx, ry, _) in &CONTOURS {
                    line(
                        win,
                        (0..=100).map(|i| {
                            let a = i as f64 * TAU / 100.;
                            f.screen(Site(cx + rx * a.cos(), CENTER_Y + ry * a.sin()))
                        }),
                        INK,
                        1.6,
                    );
                }
                cross(win, f.screen(Site(515., CENTER_Y)), 3., INK);
                if let Some(p) = &profile {
                    line(win, [f.screen(p.start), f.screen(p.end)], GREEN, 2.);
                    square(win, f.screen(p.end), 5., RUST);
                    for (i, c) in p.points.iter().enumerate() {
                        if ticks.contains(&i) {
                            dot(win, f.screen(c.site), 4.5, GREEN)
                        } else if checked {
                            diagonal_cross(win, f.screen(c.site), 3.5, RUST)
                        }
                    }
                }
                if let Some(s) = start {
                    ring(win, f.screen(s), 6., GREEN);
                }
                cursor_cross(win, f.screen(cursor), 5., crate::theme::TERRAIN_CURSOR);
            },
        )
        .size_full();
        div()
            .id("terrain-plan")
            .w_full()
            .h(px(230.))
            .flex_shrink_0()
            .bg(rgb(crate::theme::SURFACE_TERRAIN_PLAN))
            .cursor(CursorStyle::Crosshair)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if let Some(frame) = this.frame.get() {
                        let site = frame.site(event.position);
                        this.cursor = site;
                        this.mark(site);
                        cx.notify()
                    }
                }),
            )
            .child(plan)
    }

    fn plot(&self) -> impl IntoElement {
        let current = self.profile.clone();
        let checked = self.checked;
        let ticks = self.ticks.clone();
        canvas(
            |_, _, _| (),
            move |b, _, win, _| {
                let Some(profile) = &current else { return };
                let size = b.size;
                let pos = |d: f64, h: i32| {
                    point(
                        b.left()
                            + px(9.)
                            + (size.width - px(18.))
                                * (d / profile.start.distance(profile.end)) as f32,
                        b.bottom() - px(9.) - (size.height - px(18.)) * ((h - 100) as f32 / 45.),
                    )
                };
                for h in [100, 110, 120, 130, 140] {
                    line(
                        win,
                        [pos(0., h), pos(profile.start.distance(profile.end), h)],
                        crate::theme::TERRAIN_PROFILE_GRID,
                        1.,
                    )
                }
                let pts: Vec<_> = profile
                    .points
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| checked || ticks.contains(i))
                    .map(|(_, p)| pos(p.distance, p.height))
                    .collect();
                line(win, pts.iter().copied(), GREEN, 2.);
                for &p in &pts {
                    cross(win, p, 2.5, INK);
                }
            },
        )
        .w_full()
        .h(px(110.))
        .flex_shrink_0()
    }
}

fn button(keys: &WindowKeys, label: &'static str, cx: &mut App) -> Stateful<Div> {
    keys.control(label, cx)
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(crate::theme::BORDER_TERRAIN_CONTROL))
        .cursor_pointer()
        .text_sm()
        .child(label)
}

impl Render for Terrain {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.keys.frame("terrain-tool", &self.focus, Some("Terrain")).size_full().p_4().bg(rgb(PAPER)).text_color(rgb(INK)).flex().flex_col().gap_2()
            .on_action(cx.listener(|this,_:&StartAgain,_,cx|{this.new_path();cx.notify()}))
            .on_action(cx.listener(|this,_:&WestEast,_,cx|{this.example();cx.notify()}))
            .on_action(cx.listener(|this,_:&CheckWork,_,cx|{this.check();cx.notify()}))
            .on_action(cx.listener(|this,_:&Record,_,cx|{this.keep(cx);cx.notify()}))
            .on_action(cx.listener(|this,_:&CopyProfiles,_,cx|{this.copy(cx);cx.notify()}))
            .on_action(cx.listener(|this,_:&MarkPoint,_,cx|{this.mark(this.cursor);cx.notify()}))
            .on_action(cx.listener(|this,step:&MoveCursor,_,cx|{
                match step.0{-1=>this.cursor.0=(this.cursor.0-5.).max(30.),1=>this.cursor.0=(this.cursor.0+5.).min(750.),_=>{}}
                match step.1{-1=>this.cursor.1=(this.cursor.1-5.).max(65.),1=>this.cursor.1=(this.cursor.1+5.).min(372.),_=>{}}
                cx.notify()
            }))
            .child(div().flex().justify_between().child(div().font_family(crate::theme::DISPLAY_FAMILY).text_3xl().child("Terrain profile")).child(button(&self.keys, "Close · Esc", cx).on_click(cx.listener(|_,_,win,_|win.remove_window()))))
            .child("Start in the west and end in the east on the paper hill, or mark two endpoints of your own. Contours rise inward from 100 to 140 m in 10 m steps.")
            .child(div().flex().flex_wrap().gap_2().child(button(&self.keys, "West–east · W", cx).on_click(cx.listener(|this,_,_,cx|{this.example();cx.notify()}))).child(button(&self.keys, "New path · N", cx).on_click(cx.listener(|this,_,_,cx|{this.new_path();cx.notify()}))).child(button(&self.keys, "Check crossings · Enter", cx).on_click(cx.listener(|this,_,_,cx|{this.check();cx.notify()}))).child(button(&self.keys, "Record path · S", cx).on_click(cx.listener(|this,_,_,cx|{this.keep(cx);cx.notify()}))))
            .child(self.plan(cx))
            .child(div().text_sm().child("Green ring = start   ·   Rust square = end   ·   Arrow keys move the cursor   ·   Space marks its position"))
            .child(self.message.clone())
            .child(div().text_sm().child("Elevation profile • vertical range 100–145 m • horizontal distance along your transect"))
            .child(self.plot())
            .when(self.checked,|el|el.child(div().text_sm().child(self.profile.as_ref().map(|p|p.reading()).unwrap_or_default())))
            .child(div().text_sm().child("Compare the plotted turn with the profile on your paper strip. Straight segments connect the measured points."))
            .when(!self.saved.is_empty(),|el|el.child(button(&self.keys, "Copy recorded profiles · C", cx).on_click(cx.listener(|this,_,_,cx|{this.copy(cx);cx.notify()}))).children(self.saved.iter().enumerate().map(|(i,p)|div().text_sm().child(format!("Path {}. {}",i+1,p.report())))))
    }
}

#[cfg(test)]
mod tests {
    use super::{Profile, Site};
    #[test]
    fn paper_profile_matches_survey_and_reverses_with_direction() {
        let p = Profile::measure(Site(90., 218.), Site(690., 218.));
        assert_eq!(
            p.points.iter().map(|p| p.height).collect::<Vec<_>>(),
            [100, 110, 120, 130, 140, 145, 140, 130, 120, 110, 100]
        );
        let x: Vec<_> = p.points.iter().map(|p| p.site.0.round() as i32).collect();
        assert_eq!(x, [110, 230, 350, 440, 495, 515, 535, 560, 590, 630, 670]);
        assert!(p.summary().contains("end-side flank is steeper"));
        assert!(
            Profile::measure(p.end, p.start)
                .summary()
                .contains("start-side flank is steeper")
        );
    }
    #[test]
    fn handles_a_tangent_partial_crossing_and_second_path() {
        let tangent = Profile::measure(Site(50., 94.), Site(720., 94.));
        assert_eq!(tangent.points.len(), 1);
        let other = Profile::measure(Site(90., 190.), Site(690., 190.));
        assert_eq!(other.points.iter().map(|p| p.height).max(), Some(130));
        assert!(other.summary().contains("end-side flank"));
        assert!(
            Profile::measure(Site(50., 50.), Site(720., 50.))
                .points
                .is_empty()
        );
        assert!(
            Profile::measure(Site(50., 50.), Site(50., 50.))
                .points
                .is_empty()
        );
    }
}
