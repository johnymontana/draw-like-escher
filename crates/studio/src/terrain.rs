//! Trace and measure the contours of the hill used in the paper lesson.
use crate::canvas::{
    CachedBounds, Coord, Frame, SharedPaths, cursor_cross, diagonal_cross, dot, ring, square,
};
use crate::keymap::{CheckWork, CopyProfiles, MarkPoint, MoveCursor, Record, StartAgain, WestEast};
use crate::player::accessibility::{WindowKeys, heading, status, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use std::f64::consts::TAU;

const CONTOURS: [(f64, f64, f64, i32); 5] = [
    // Center x, horizontal radius, vertical radius, surveyed elevation.
    (390., 280., 124., 100),
    (430., 200., 93., 110),
    (470., 120., 65., 120),
    (500., 60., 39., 130),
    (515., 20., 15., 140),
];
const CENTER_Y: f64 = 218.;
/// The surveyed 145 m spot height at the top of the paper hill.
const SUMMIT: Site = Site(515., CENTER_Y);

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
            let summit = SUMMIT;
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
                "The two flanks are equally steep over this interval.".to_owned()
            } else {
                let (steeper, other) = if a < b {
                    ("start-side", "end-side")
                } else {
                    ("end-side", "start-side")
                };
                match fraction(a.min(b) / a.max(b)) {
                    Some(part) => format!(
                        "The {steeper} flank is steeper: its run is about {part} as long as the {other} run."
                    ),
                    None => format!("The {steeper} flank is slightly steeper."),
                }
            };
            format!(
                "Between {low} and {high} m, the start-side run is {} of the path and the end-side run {}. {side}",
                self.share(a),
                self.share(b)
            )
        } else {
            "A two-flank comparison needs two elevations crossed on both sides. Try a path across the hill.".into()
        }
    }

    /// A distance along the path as a share of its whole length, which a paper strip laid
    /// along the same line shows at any print size: "23%".
    fn share(&self, distance: f64) -> String {
        let length = self.start.distance(self.end);
        format!("{:.0}%", 100. * distance / length.max(1.))
    }

    /// Each crossing's height and how far along the path it lies.
    fn reading(&self) -> String {
        self.points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let along = if i == 0 { " of the way along" } else { "" };
                format!("{} m at {}{along}", p.height, self.share(p.distance))
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn report(&self) -> String {
        let start = place(self.start);
        // A place with a direction ends in a clause, closed by a comma before "to".
        let pause = if start.contains(',') { "," } else { "" };
        format!(
            "From {start}{pause} to {}. Crossings: {}. {}",
            place(self.end),
            self.reading(),
            self.summary()
        )
    }
}

/// "a third" for a ratio near 1/3: how much shorter the steeper run is, in words a drawer can
/// check with dividers. `None` when the two runs are nearly the same.
fn fraction(ratio: f64) -> Option<&'static str> {
    const PARTS: [(f64, &str); 6] = [
        (3. / 4., "three quarters"),
        (2. / 3., "two thirds"),
        (1. / 2., "half"),
        (1. / 3., "a third"),
        (1. / 4., "a quarter"),
        (1. / 5., "a fifth"),
    ];
    if ratio >= 0.875 {
        return None;
    }
    if ratio < 0.15 {
        return Some("less than a fifth");
    }
    PARTS
        .iter()
        .min_by(|a, b| (a.0 - ratio).abs().total_cmp(&(b.0 - ratio).abs()))
        .map(|&(_, words)| words)
}

/// Where a point lies on the paper hill, as a map reader names it: between which contours,
/// and in which compass direction from the summit. Never as coordinates.
fn place(site: Site) -> String {
    let (dx, north) = (site.0 - SUMMIT.0, SUMMIT.1 - site.1);
    if dx.hypot(north) < 8. {
        return "the summit".to_owned();
    }
    let inside = CONTOURS
        .iter()
        .filter(|&&(cx, rx, ry, _)| {
            ((site.0 - cx) / rx).powi(2) + ((site.1 - CENTER_Y) / ry).powi(2) < 1.
        })
        .count();
    let band = match inside {
        0 => format!("outside the {} m contour", CONTOURS[0].3),
        n if n == CONTOURS.len() => format!("inside the {} m contour", CONTOURS[n - 1].3),
        n => format!(
            "between the {} and {} m contours",
            CONTOURS[n - 1].3,
            CONTOURS[n].3
        ),
    };
    const DIRECTIONS: [&str; 8] = [
        "east",
        "north-east",
        "north",
        "north-west",
        "west",
        "south-west",
        "south",
        "south-east",
    ];
    let sector = (north.atan2(dx).to_degrees() / 45.).round().rem_euclid(8.) as usize;
    format!("{band}, {} of the summit", DIRECTIONS[sector])
}

impl From<Site> for Coord {
    fn from(Site(x, y): Site) -> Self {
        Coord::new(x, y)
    }
}

/// The paper hill's 720 × 310 map area, centered on the plan.
fn plan_frame(bounds: Bounds<Pixels>) -> Frame {
    Frame::centered(bounds, Coord::new(390., CENTER_Y), Coord::new(720., 310.))
}

fn line(
    window: &mut Window,
    points: impl IntoIterator<Item = Point<Pixels>>,
    color: crate::theme::Colour,
    width: f32,
) {
    let points: Vec<_> = points.into_iter().collect();
    crate::canvas::stroke(window, &points, color, width)
}

fn cross(window: &mut Window, p: Point<Pixels>, size: f32, color: crate::theme::Colour) {
    let across = point(px(size), px(0.));
    let down = point(px(0.), px(size));
    line(window, [p - across, p + across], color, 2.);
    line(window, [p - down, p + down], color, 2.);
}

// The start, end, tick and cursor marks come from the canvas toolkit (I-state-contrast).

#[derive(Default)]
struct TerrainRecords(Vec<Profile>);
impl Global for TerrainRecords {}

pub(crate) fn stage(keys: WindowKeys, cx: &mut App) -> Entity<Terrain> {
    if !cx.has_global::<TerrainRecords>() {
        cx.set_global(TerrainRecords::default())
    }
    cx.new(|cx| {
        let mut terrain = Terrain {
            focus: cx.focus_handle(),
            keys,
            plan: CachedBounds::default(),
            contours: Default::default(),
            cursor: Site(100., 218.),
            example_route: true,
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
}

impl Focusable for Terrain {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

pub(crate) struct Terrain {
    focus: FocusHandle,
    keys: WindowKeys,
    plan: CachedBounds,
    /// The contour lines never change, so they are rebuilt only when the plan is resized.
    contours: SharedPaths<Bounds<Pixels>>,
    cursor: Site,
    example_route: bool,
    start: Option<Site>,
    profile: Option<Profile>,
    ticks: Vec<usize>,
    checked: bool,
    message: String,
    saved: Vec<Profile>,
}

impl Terrain {
    fn example(&mut self) {
        self.example_route = true;
        self.start = Some(Site(90., CENTER_Y));
        self.profile = Some(Profile::measure(Site(90., CENTER_Y), Site(690., CENTER_Y)));
        self.ticks.clear();
        self.checked = false;
        self.message="West → east. Place ticks where the transect crosses a contour. The small cross at the summit is a surveyed 145 m spot height.".into();
    }
    fn new_path(&mut self) {
        self.example_route = false;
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
                "{} of {} survey marks placed. Filled dots are yours. Diagonal crosses show the others. {}",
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

    /// The plan's state in words: the hill, the marked endpoints and where the cursor is.
    fn describe(&self) -> String {
        let east = (100. * (self.cursor.0 - 30.) / 720.).round();
        let south = (100. * (self.cursor.1 - 65.) / 307.).round();
        let path = match (&self.start, &self.profile) {
            (_, Some(_)) => "Start and end marked; the path crosses the contours.",
            (Some(_), None) => "Start marked; mark the end.",
            (None, None) => "No points marked.",
        };
        format!(
            "Contour map of a hill, rising inward from 100 to 140 metres. {path} The cursor is \
             {east}% of the way east and {south}% of the way south."
        )
    }

    fn plan(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let bounds = self.plan.clone();
        let contours = self.contours.clone();
        let start = self.start;
        let cursor = self.cursor;
        let profile = self.profile.clone();
        let route_colour = if self.example_route {
            crate::theme::ACCENT
        } else {
            crate::theme::TERRAIN_ROUTE
        };
        let ticks = self.ticks.clone();
        let checked = self.checked;
        let plan = crate::canvas::tracked(bounds, move |bounds, win| {
            let f = plan_frame(bounds);
            contours.borrow_mut().paint(win, bounds, |layer| {
                for &(cx, rx, ry, _) in &CONTOURS {
                    let ring: Vec<_> = (0..=100)
                        .map(|i| {
                            let a = i as f64 * TAU / 100.;
                            f.screen(Site(cx + rx * a.cos(), CENTER_Y + ry * a.sin()))
                        })
                        .collect();
                    layer.stroke(&ring, false, crate::theme::TEXT_TOOL, 1.6);
                }
            });
            cross(
                win,
                f.screen(Site(515., CENTER_Y)),
                3.,
                crate::theme::TEXT_TOOL,
            );
            if let Some(p) = &profile {
                line(win, [f.screen(p.start), f.screen(p.end)], route_colour, 2.);
                square(win, f.screen(p.end), 5., route_colour);
                for (i, c) in p.points.iter().enumerate() {
                    if ticks.contains(&i) {
                        dot(win, f.screen(c.site), 4.5, crate::theme::TERRAIN_ROUTE)
                    } else if checked {
                        diagonal_cross(win, f.screen(c.site), 3.5, crate::theme::TERRAIN_CHECK)
                    }
                }
            }
            if let Some(s) = start {
                ring(win, f.screen(s), 6., route_colour);
            }
            cursor_cross(win, f.screen(cursor), 5., crate::theme::TERRAIN_CURSOR);
        })
        .size_full();
        div()
            .id("terrain-plan")
            // The map is drawn, so its state is told in words.
            .role(Role::Image)
            .aria_label(self.describe())
            .w_full()
            .h(px(230.))
            .flex_shrink_0()
            .bg(rgb(crate::theme::SURFACE_TERRAIN_PLAN))
            .cursor(CursorStyle::Crosshair)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if let Some(bounds) = this.plan.get() {
                        let Coord { x, y } = plan_frame(bounds).model(event.position);
                        let site = Site(x, y);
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
        let route_colour = if self.example_route {
            crate::theme::ACCENT
        } else {
            crate::theme::TERRAIN_ROUTE
        };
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
                line(win, pts.iter().copied(), route_colour, 2.);
                for &p in &pts {
                    cross(win, p, 2.5, crate::theme::TEXT_TOOL);
                }
            },
        )
        .w_full()
        .h(px(230.))
        .flex_shrink_0()
    }
}

fn button(keys: &WindowKeys, label: &'static str, cx: &mut App) -> Stateful<Div> {
    keys.control(label, label, cx)
        .px(crate::theme::SMALL_CONTROL_PAD_X)
        .py(crate::theme::SMALL_CONTROL_PAD_Y)
        .rounded(crate::theme::RADIUS_CONTROL)
        .border_1()
        .border_color(rgb(crate::theme::BORDER_TERRAIN_CONTROL))
        .cursor_pointer()
        .text_sm()
        .child(label)
}

impl crate::tool_reading::ReadableTool for Terrain {
    fn reading(&self, _: &App) -> crate::tool_reading::ToolReading {
        let mut page = crate::tool_reading::ToolReading::new("Terrain profile");
        page.paragraph(self.describe());
        page.paragraph("Use West to east or mark two endpoints for a new path. Arrows move the cursor and Space places a mark.");
        page.paragraph(format!("{} crossing ticks placed.", self.ticks.len()));
        page.paragraph(&self.message);
        if let Some(profile) = self.profile.as_ref().filter(|_| self.checked) {
            page.heading("Checked profile");
            page.paragraph(profile.report());
        }
        for (i, profile) in self.saved.iter().enumerate() {
            page.heading(&format!("Recorded path {}", i + 1));
            page.paragraph(profile.report());
        }
        page
    }
}

impl Render for Terrain {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.keys.embedded_frame("terrain-tool", &self.focus, Some("Terrain")).size_full().p(crate::theme::CANVAS_WINDOW_PAD).bg(rgb(crate::theme::SURFACE)).text_color(rgb(crate::theme::TEXT_TOOL)).flex().flex_col().gap(crate::theme::GAP_ROW)
            .on_action(cx.listener(|this,_:&StartAgain,_,cx|{this.new_path();cx.notify()}))
            .on_action(cx.listener(|this,_:&WestEast,_,cx|{this.example();cx.notify()}))
            .on_action(cx.listener(|this,_:&CheckWork,_,cx|{this.check();cx.notify()}))
            .on_action(cx.listener(|this,_:&Record,_,cx|{this.keep(cx);cx.notify()}))
            .on_action(cx.listener(|this,_:&CopyProfiles,_,cx|{this.copy(cx);cx.notify()}))
            .on_action(cx.listener(|this,_:&MarkPoint,_,cx|{this.mark(this.cursor);cx.notify()}))
            .on_action(cx.listener(|this,step:&MoveCursor,_,cx|{
                this.cursor.0 = (this.cursor.0 + 5. * f64::from(step.0)).clamp(30., 750.);
                this.cursor.1 = (this.cursor.1 + 5. * f64::from(step.1)).clamp(65., 372.);
                cx.notify()
            }))
            .child(heading("terrain-title", 1, "Terrain profile").font_family(crate::theme::DISPLAY_FAMILY).text_3xl())
            .child(words("terrain-intro", "Start in the west and end in the east on the paper hill, or mark two endpoints of your own. Contours rise inward from 100 to 140 m in 10 m steps."))
            .child(div().flex().flex_wrap().gap(crate::theme::GAP_ROW).child(button(&self.keys, "West to east", cx).on_click(cx.listener(|this,_,_,cx|{this.example();cx.notify()}))).child(button(&self.keys, "New path", cx).on_click(cx.listener(|this,_,_,cx|{this.new_path();cx.notify()}))).child(button(&self.keys, "Check crossings", cx).on_click(cx.listener(|this,_,_,cx|{this.check();cx.notify()}))).child(button(&self.keys, "Record path", cx).on_click(cx.listener(|this,_,_,cx|{this.keep(cx);cx.notify()}))))
            .child(div().flex().gap(crate::theme::GAP_BLOCK)
                .map(|row| if f32::from(window.viewport_size().width) / f32::from(window.rem_size()) < 48. { row.flex_col() } else { row })
                .child(div().flex_1().min_w_0().child(self.plan(cx))
                    .child(words("terrain-key", "The ring marks the start and the square marks the end. Move with arrows, travel four steps with Shift and an arrow, and mark with Space.")))
                .child(div().flex_1().min_w_0().child(div().id("terrain-plot").role(Role::Image).aria_label(match (&self.profile, self.checked) {
                    (Some(profile), true) => format!("Elevation profile: {}", profile.reading()),
                    (Some(_), false) => "Elevation profile of your path, before the check.".to_owned(),
                    (None, _) => "Elevation profile, empty until you mark a path.".to_owned(),
                }).child(self.plot())).child(words("plot-caption", "Elevation profile • vertical range 100–145 m • horizontal distance along your transect"))))
            .child(status("terrain-message", self.message.clone()))
            .when(self.checked,|el|el.child(div().text_sm().child(words("reading", self.profile.as_ref().map(|p|p.reading()).unwrap_or_default()))))
            .child(div().text_sm().child(words("plot-note", "Compare the plotted turn with the profile on your paper strip. Straight segments connect the measured points.")))
            .when(!self.saved.is_empty(),|el|el.child(button(&self.keys, "Copy recorded profiles", cx).on_click(cx.listener(|this,_,_,cx|{this.copy(cx);cx.notify()}))).children(self.saved.iter().enumerate().map(|(i,p)|div().text_sm().child(words(("saved", i), format!("Path {}. {}",i+1,p.report()))))))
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
    /// The profile names its ends by contour and compass direction and its distances as
    /// shares of the path, so the same reading can be found on any printed copy of the hill
    /// (I-craft-wording).
    #[test]
    fn the_report_speaks_of_contours_directions_and_shares_of_the_path() {
        let p = Profile::measure(Site(90., 218.), Site(690., 218.));
        let report = p.report();
        assert!(
            report.starts_with(
                "From outside the 100 m contour, west of the summit, to outside the 100 m contour, east of the summit. Crossings: 100 m at 3% of the way along, 110 m at 23%, "
            ),
            "{report}"
        );
        assert!(report.contains("145 m at 71%"), "{report}");
        assert!(
            report.contains(
                "Between 100 and 140 m, the start-side run is 64% of the path and the end-side run 22%. The end-side flank is steeper: its run is about a third as long as the start-side run."
            ),
            "{report}"
        );
        for raw in ["(90", "units", "→"] {
            assert!(!report.contains(raw), "{report}");
        }
        assert_eq!(super::place(Site(515., 218.)), "the summit");
        assert_eq!(
            super::place(Site(470., 160.)),
            "between the 120 and 130 m contours, north-west of the summit"
        );
        assert_eq!(
            super::place(Site(520., 228.)),
            "inside the 140 m contour, south-east of the summit"
        );
        let from_summit = Profile::measure(Site(515., 218.), Site(690., 218.)).report();
        assert!(
            from_summit.starts_with("From the summit to outside"),
            "{from_summit}"
        );
        assert_eq!(super::fraction(0.95), None);
        assert_eq!(super::fraction(0.5), Some("half"));
        assert_eq!(super::fraction(0.1), Some("less than a fifth"));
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
