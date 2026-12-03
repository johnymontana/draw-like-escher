//! Pencil checks on landmarks chosen by the learner on an unmodified local image.
use crate::keymap::{
    CheckWork, MarkPoint, MoveCursor, Predict, RepeatUnaided, StartAgain, ToggleZoom, UndoMark,
};
use crate::player::accessibility::WindowKeys;
use gpui::{prelude::*, *};
use std::{cell::Cell, path::PathBuf, rc::Rc};

const GREEN: u32 = crate::theme::GUIDE_CONSTRUCTION;
const RUST: u32 = crate::theme::GUIDE_REFERENCE;
const PAPER: u32 = crate::theme::SURFACE;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Pixel {
    x: f64,
    y: f64,
}
impl Pixel {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

struct Measurement {
    ab: f64,
    ac: f64,
    angle: f64,
    plumb: f64,
}

fn measure(marks: &[Pixel]) -> Option<Measurement> {
    let [a, b, c] = marks else { return None };
    let ab = a.distance(*b);
    let ac = a.distance(*c);
    if ab < 0.5 || ac < 0.5 {
        return None;
    }
    let cosine = ((b.x - a.x) * (c.x - a.x) + (b.y - a.y) * (c.y - a.y)) / (ab * ac);
    Some(Measurement {
        ab,
        ac,
        angle: cosine.clamp(-1., 1.).acos().to_degrees(),
        plumb: b.x - a.x,
    })
}

#[derive(Clone, Copy)]
struct ImageFrame {
    origin: Pixel,
    scale: f64,
}
impl ImageFrame {
    fn fit(image: Pixel, panel: Pixel, zoom: bool, anchor: Pixel) -> Self {
        let scale = (panel.x / image.x).min(panel.y / image.y) * if zoom { 2. } else { 1. };
        // Keep the chosen spot near the center at 2× while preventing empty panning margins.
        let offset = |length: f64, space: f64, anchor: f64| {
            let size = length * scale;
            if size <= space {
                (space - size) / 2.
            } else {
                (space / 2. - anchor * scale).clamp(space - size, 0.)
            }
        };
        Self {
            scale,
            origin: Pixel::new(
                offset(image.x, panel.x, anchor.x),
                offset(image.y, panel.y, anchor.y),
            ),
        }
    }
    fn view(self, p: Pixel) -> Pixel {
        Pixel::new(
            self.origin.x + p.x * self.scale,
            self.origin.y + p.y * self.scale,
        )
    }
    fn original(self, p: Pixel) -> Pixel {
        Pixel::new(
            (p.x - self.origin.x) / self.scale,
            (p.y - self.origin.y) / self.scale,
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Mark,
    Shown,
    Unaided,
}
struct Guide {
    focus: FocusHandle,
    keys: WindowKeys,
    image: Option<PathBuf>,
    dimensions: Pixel,
    title: String,
    marks: Vec<Pixel>,
    prediction: Option<&'static str>,
    phase: Phase,
    zoom: bool,
    anchor: Pixel,
    cursor: Pixel,
    screen_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    message: String,
}

pub fn open(cx: &mut App, image: Option<PathBuf>, title: String) -> anyhow::Result<()> {
    let source_size = image.as_ref().map(|file| {
        ::image::ImageReader::open(file)?
            .with_guessed_format()?
            .into_dimensions()
    });
    let (image,dimensions,message) = match source_size {
        Some(Ok((w,h))) if w>0 && h>0 =>(image,Pixel::new(w as f64,h as f64),"A is the corner. Place B and C on the two edges you want to compare.".into()),
        Some(_)=>(None,Pixel::new(1.,1.),"This local image could not be read. You can carry out the same landmark test on paper.".into()),
        None=>(None,Pixel::new(1.,1.),String::new()),
    };
    cx.open_window(
        WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Pencil comparison".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(880.), px(730.)),
                cx,
            ))),
            ..Default::default()
        },
        |win, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                focus.focus(win);
                Guide {
                    focus,
                    keys: WindowKeys::default(),
                    image,
                    dimensions,
                    title,
                    marks: Vec::new(),
                    prediction: None,
                    phase: Phase::Mark,
                    zoom: false,
                    anchor: Pixel::new(dimensions.x / 2., dimensions.y / 2.),
                    cursor: Pixel::new(dimensions.x / 2., dimensions.y / 2.),
                    screen_bounds: Rc::new(Cell::new(None)),
                    message,
                }
            })
        },
    )?;
    Ok(())
}

const PREDICTIONS: [&str; 3] = ["AC is shorter", "About equal", "AC is longer"];
impl Guide {
    fn reset(&mut self) {
        self.marks.clear();
        self.prediction = None;
        self.phase = Phase::Mark;
        self.zoom = false;
        self.message =
            "Try a fresh set of landmarks. Make your prediction before checking it.".into();
    }
    fn place(&mut self, p: Pixel) {
        if self.phase != Phase::Mark {
            return;
        }
        if !(0.0..=self.dimensions.x).contains(&p.x) || !(0.0..=self.dimensions.y).contains(&p.y) {
            return;
        }
        if self.marks.len() == 3 {
            self.message =
                "Three landmarks placed. Undo the last to move C, or reset to move A.".into();
            return;
        }
        if self.marks.iter().any(|m| m.distance(p) < 0.5) {
            self.message = "Choose three distinct landmarks.".into();
            return;
        }
        self.cursor = p;
        self.marks.push(p);
        self.message = match self.marks.len() {
            1 => "A marked. Place B on the first edge.",
            2 => "B marked. Place C on the second edge.",
            _ => "C marked. Predict how AC compares with AB, then reveal the measurements.",
        }
        .into();
    }
    fn reveal(&mut self) {
        if self.prediction.is_none() {
            self.message = "Choose a prediction before revealing the guides.".into();
            return;
        }
        if self.image.is_none() {
            self.phase = Phase::Shown;
            self.message = "Check your prediction now using the pencil procedure below.".into();
            return;
        }
        if measure(&self.marks).is_none() {
            self.message =
                "Place three distinct landmarks first, with A at their shared corner.".into();
            return;
        }
        self.phase = Phase::Shown;
        self.message =
            "Check the measured angle at A and the relative length against your prediction.".into();
    }
    fn zoom(&mut self) {
        if !self.zoom {
            self.anchor = if self.marks.is_empty() {
                self.cursor
            } else {
                let n = self.marks.len() as f64;
                Pixel::new(
                    self.marks.iter().map(|p| p.x).sum::<f64>() / n,
                    self.marks.iter().map(|p| p.y).sum::<f64>() / n,
                )
            };
        }
        self.zoom = !self.zoom;
    }
    fn unaided(&mut self) {
        self.phase = Phase::Unaided;
        self.zoom = false;
        self.message="Cover your measurements. Repeat the check unaided on a fresh drawing, then compare your observations.".into();
    }
    fn result(&self) -> Option<String> {
        if self.phase != Phase::Shown {
            return None;
        }
        let m = measure(&self.marks)?;
        let direction = if m.plumb < 0. { "left of" } else { "right of" };
        Some(format!(
            "AC is {:.2} × AB. The angle BAC is {:.1}°. B is {:.1} source pixels {direction} the vertical through A.",
            m.ac / m.ab,
            m.angle,
            m.plumb.abs()
        ))
    }
    fn picture(&self, path: PathBuf, panel: Pixel, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = ImageFrame::fit(self.dimensions, panel, self.zoom, self.anchor);
        let bounds = self.screen_bounds.clone();
        let marks = self.marks.clone();
        let phase = self.phase;
        let cursor = self.cursor;
        let dims = self.dimensions;
        let drawing = canvas(
            move |b, _, _| bounds.set(Some(b)),
            move |b, _, win, _| {
                if phase == Phase::Unaided {
                    return;
                }
                let screen = |p: Pixel| {
                    let p = frame.view(p);
                    point(b.left() + px(p.x as f32), b.top() + px(p.y as f32))
                };
                if phase == Phase::Shown
                    && let [a, b, c] = marks.as_slice()
                {
                    stroke(win, &[screen(*b), screen(*a), screen(*c)], GREEN, 2.5);
                    stroke(
                        win,
                        &[screen(Pixel::new(a.x, 0.)), screen(Pixel::new(a.x, dims.y))],
                        RUST,
                        1.5,
                    );
                }
                for (index, m) in marks.iter().enumerate() {
                    let p = screen(*m);
                    // Distinguish the common vertex from the two end marks without relying on color.
                    let radius = if index == 0 { 6. } else { 4. };
                    let ring: Vec<_> = (0..=16)
                        .map(|i| {
                            let a = i as f32 * std::f32::consts::TAU / 16.;
                            p + point(px(radius * a.cos()), px(radius * a.sin()))
                        })
                        .collect();
                    stroke(win, &ring, crate::theme::GUIDE_HALO, 4.);
                    stroke(win, &ring, GREEN, 2.);
                }
                if phase == Phase::Mark {
                    // The marking cursor: a 3 px cross over a light halo, so it reads on any
                    // image (I-state-contrast).
                    let p = screen(cursor);
                    let width = crate::theme::CURSOR_STROKE;
                    let halo = width + 2. * crate::theme::CURSOR_HALO_WIDTH;
                    let strokes = [(halo, px(7.5), crate::theme::FOCUS_HALO), (width, px(6.), RUST)];
                    for (w, d, color) in strokes {
                        stroke(win, &[p - point(d, px(0.)), p + point(d, px(0.))], color, w);
                        stroke(win, &[p - point(px(0.), d), p + point(px(0.), d)], color, w);
                    }
                }
            },
        )
        .absolute()
        .inset_0();
        let mut surface = div()
            .id("landmark-image")
            .w(px(panel.x as f32))
            .h(px(panel.y as f32))
            .flex_shrink_0()
            .relative()
            .overflow_hidden()
            .bg(rgb(crate::theme::SURFACE_GUIDE_IMAGE))
            .cursor(CursorStyle::Crosshair)
            .child(
                img(path)
                    .absolute()
                    .left(px(frame.origin.x as f32))
                    .top(px(frame.origin.y as f32))
                    .w(px((dims.x * frame.scale) as f32))
                    .h(px((dims.y * frame.scale) as f32))
                    .object_fit(ObjectFit::Contain),
            )
            .child(drawing);
        if phase != Phase::Unaided {
            for (i, &p) in self.marks.iter().enumerate() {
                let pos = frame.view(p);
                surface = surface.child(
                    div()
                        .absolute()
                        .left(px(pos.x as f32 + 7.))
                        .top(px(pos.y as f32 - 16.))
                        .px_1()
                        .bg(rgb(PAPER))
                        .text_color(rgb(GREEN))
                        .text_xs()
                        .child(["A", "B", "C"][i]),
                );
            }
        }
        surface.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if let Some(b) = this.screen_bounds.get() {
                    let p = Pixel::new(
                        f64::from(f32::from(event.position.x - b.left())),
                        f64::from(f32::from(event.position.y - b.top())),
                    );
                    this.place(frame.original(p));
                    cx.notify();
                }
            }),
        )
    }
}

fn stroke(win: &mut Window, points: &[Point<Pixels>], color: u32, width: f32) {
    let Some((&first, rest)) = points.split_first() else {
        return;
    };
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(first);
    for &p in rest {
        path.line_to(p)
    }
    if let Ok(p) = path.build() {
        win.paint_path(p, rgb(color))
    }
}

fn button(keys: &WindowKeys, label: &'static str, cx: &mut App) -> Stateful<Div> {
    keys.control(label, cx)
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(crate::theme::BORDER_GUIDES_CONTROL))
        .text_sm()
        .cursor_pointer()
        .child(label)
}

impl Render for Guide {
    fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let image = self.image.clone();
        let panel = Pixel::new(
            (f64::from(f32::from(win.viewport_size().width)) - 40.).max(96.),
            (f64::from(f32::from(win.viewport_size().height)) * 0.47).clamp(150., 460.),
        );
        let retry = self.phase == Phase::Unaided;
        self.keys.frame("comparison-guides", &self.focus, Some("Guides")).size_full().p_4().flex().flex_col().gap_2().bg(rgb(PAPER)).text_color(rgb(crate::theme::TEXT_GUIDES))
            .on_action(cx.listener(|this,_:&ToggleZoom,_,cx|{this.zoom();cx.notify()}))
            .on_action(cx.listener(|this,_:&MarkPoint,_,cx|{this.place(this.cursor);cx.notify()}))
            .on_action(cx.listener(|this,_:&CheckWork,_,cx|{this.reveal();cx.notify()}))
            .on_action(cx.listener(|this,_:&RepeatUnaided,_,cx|{this.unaided();cx.notify()}))
            .on_action(cx.listener(|this,_:&StartAgain,_,cx|{this.reset();cx.notify()}))
            .on_action(cx.listener(|this,_:&UndoMark,_,cx|if this.phase==Phase::Mark{this.marks.pop();cx.notify()}))
            .on_action(cx.listener(|this,choice:&Predict,_,cx|if this.phase==Phase::Mark{this.prediction=Some(PREDICTIONS[choice.0]);cx.notify()}))
            .on_action(cx.listener(|this,step:&MoveCursor,_,cx|{
                let step_x=(this.dimensions.x/120.).max(1.);let step_y=(this.dimensions.y/120.).max(1.);
                match step.0{-1=>this.cursor.x=(this.cursor.x-step_x).max(0.),1=>this.cursor.x=(this.cursor.x+step_x).min(this.dimensions.x),_=>{}}
                match step.1{-1=>this.cursor.y=(this.cursor.y-step_y).max(0.),1=>this.cursor.y=(this.cursor.y+step_y).min(this.dimensions.y),_=>{}}
                cx.notify()
            }))
            .child(div().flex().justify_between().child(div().font_family(crate::theme::DISPLAY_FAMILY).text_3xl().child("Pencil comparison")).child(button(&self.keys, "Close · Esc", cx).on_click(cx.listener(|_,_,win,_|win.remove_window()))))
            .child(self.title.clone())
            .when_some(image.clone(),|el,path|el.child(self.picture(path,panel,cx))
                .child(div().text_sm().child(format!("Original raster orientation · {:.0} × {:.0} px · {} view · Arrow keys move the cursor; Space marks it.",self.dimensions.x,self.dimensions.y,if self.zoom{"2×"}else{"fitted"}))))
            .when(image.is_none()&&!retry,|el|el.child("Paper check. Choose one corner A and mark B and C on its two edges. Predict which span is longer before you measure."))
            .when(self.phase==Phase::Mark,|el|el.child(div().flex().flex_wrap().gap_2().children(PREDICTIONS.into_iter().enumerate().map(|(i,pred)|button(&self.keys, pred, cx).when(self.prediction==Some(pred),|b|b.bg(rgb(crate::theme::GUIDE_PREDICTION_CHOSEN)).text_color(rgb(crate::theme::ON_SELECTED))).on_click(cx.listener(move|this,_,_,cx|{this.prediction=Some(PREDICTIONS[i]);cx.notify()})))))
                .child(div().flex().flex_wrap().gap_2().child(button(&self.keys, "Reveal check · Enter", cx).on_click(cx.listener(|this,_,_,cx|{this.reveal();cx.notify()}))).when(image.is_some(),|row|row.child(button(&self.keys, "Undo mark", cx).on_click(cx.listener(|this,_,_,cx|{this.marks.pop();cx.notify()})))) ))
            .when(self.phase==Phase::Shown,|el|el.when_some(self.prediction,|el,pred|el.child(format!("Your prediction • {pred}"))).when_some(self.result(),|el,result|el.child(result)).when(image.is_none(),|el|el.child("Put A at a plumb pencil held upright. Is B to the left or right? Transfer AB onto a paper strip, then compare AC in units of AB. Trace both rays meeting at A onto a corner of scrap to compare the angle.")).child(button(&self.keys, "Dismiss and repeat unaided · H", cx).on_click(cx.listener(|this,_,_,cx|{this.unaided();cx.notify()}))))
            .when(image.is_some()&&!retry,|el|el.child(button(&self.keys, "Change zoom · Z", cx).on_click(cx.listener(|this,_,_,cx|{this.zoom();cx.notify()}))))
            .child(self.message.clone())
            .child(button(&self.keys, "Start again · N", cx).on_click(cx.listener(|this,_,_,cx|{this.reset();cx.notify()})))
    }
}

#[cfg(test)]
mod tests {
    use super::{ImageFrame, Pixel, measure};
    #[test]
    fn known_triangle_measures_at_shared_vertex() {
        let points = [
            Pixel::new(20., 80.),
            Pixel::new(50., 80.),
            Pixel::new(20., 40.),
        ];
        let m = measure(&points).unwrap();
        assert!((m.angle - 90.).abs() < 1e-8 && (m.ac / m.ab - 4. / 3.).abs() < 1e-8);
        assert_eq!(m.plumb, 30.);
        assert!(measure(&[points[0], points[0], points[2]]).is_none());
    }
    #[test]
    fn marks_stay_in_original_pixels_across_zoom_and_resize() {
        let image = Pixel::new(800., 400.);
        let mark = Pixel::new(679., 127.);
        for panel in [Pixel::new(450., 360.), Pixel::new(900., 300.)] {
            for zoom in [false, true] {
                let frame = ImageFrame::fit(image, panel, zoom, mark);
                assert!(frame.original(frame.view(mark)).distance(mark) < 1e-8);
            }
        }
    }
}
