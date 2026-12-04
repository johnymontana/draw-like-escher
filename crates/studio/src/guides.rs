//! Pencil checks on landmarks chosen by the learner on an unmodified local image.
use crate::canvas::{CachedBounds, Coord as Pixel, ImageFrame};
use crate::keymap::{
    CheckWork, MarkPoint, MoveCursor, Predict, RepeatUnaided, StartAgain, ToggleZoom, UndoMark,
};
use crate::player::accessibility::{StudioControl, WindowKeys, group, heading, status, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use std::path::PathBuf;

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
    screen_bounds: CachedBounds,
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
                focus.focus(win, cx);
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
                    screen_bounds: CachedBounds::default(),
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
            "AC is {:.2} × AB. The angle BAC is {:.1}°. B is {:.2} × AB {direction} the vertical through A.",
            m.ac / m.ab,
            m.angle,
            m.plumb.abs() / m.ab
        ))
    }
    /// The picture's state in words: which marks are placed and where the cursor is.
    fn describe(&self) -> String {
        let marks = match self.marks.len() {
            0 => "No marks yet.".to_owned(),
            1 => "Mark A placed.".to_owned(),
            2 => "Marks A and B placed.".to_owned(),
            _ => "Marks A, B and C placed.".to_owned(),
        };
        let share = |at: f64, of: f64| (100. * at / of.max(1.)).round() as u32;
        let mut text = format!("Your drawing, {}. {marks}", self.title);
        if self.phase == Phase::Mark {
            text.push_str(&format!(
                " The cursor is {}% across and {}% down.",
                share(self.cursor.x, self.dimensions.x),
                share(self.cursor.y, self.dimensions.y)
            ));
        }
        if self.phase == Phase::Shown && self.marks.len() == 3 {
            text.push_str(" The check draws lines from A to B and C and the vertical through A.");
        }
        text
    }

    fn picture(&self, path: PathBuf, panel: Pixel, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = ImageFrame::fit(self.dimensions, panel, self.zoom, self.anchor);
        let bounds = self.screen_bounds.clone();
        let marks = self.marks.clone();
        let phase = self.phase;
        let cursor = self.cursor;
        let dims = self.dimensions;
        let drawing = crate::canvas::overlay(bounds, move |b, win| {
            if phase == Phase::Unaided {
                return;
            }
            let screen = |p: Pixel| frame.screen(b, p);
            if phase == Phase::Shown
                && let [a, b, c] = marks.as_slice()
            {
                stroke(
                    win,
                    &[screen(*b), screen(*a), screen(*c)],
                    crate::theme::GUIDE_CONSTRUCTION,
                    2.5,
                );
                stroke(
                    win,
                    &[screen(Pixel::new(a.x, 0.)), screen(Pixel::new(a.x, dims.y))],
                    crate::theme::GUIDE_REFERENCE,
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
                stroke(win, &ring, crate::theme::GUIDE_MARK, 2.);
            }
            if phase == Phase::Mark {
                // The marking cursor: a 3 px cross over a light halo, so it reads on any
                // image (I-state-contrast).
                let p = screen(cursor);
                crate::canvas::cursor_cross(win, p, 6., crate::theme::GUIDE_CURSOR);
            }
        });
        let mut surface = crate::canvas::image_stage(
            "landmark-image",
            path,
            dims,
            panel,
            frame,
            crate::theme::SURFACE_GUIDE_IMAGE,
        )
        // The marks and cursor are drawn, so the picture tells them in words.
        .role(Role::Image)
        .aria_label(self.describe())
        .child(drawing);
        if phase != Phase::Unaided {
            for (i, &p) in self.marks.iter().enumerate() {
                let pos = frame.view(p);
                surface = surface.child(
                    div()
                        .absolute()
                        .left(px(pos.x as f32 + 7.))
                        .top(px(pos.y as f32 - 16.))
                        .px(crate::theme::TAG_PAD_X)
                        .bg(rgb(crate::theme::SURFACE))
                        .text_color(rgb(crate::theme::GUIDE_MARK))
                        .text_xs()
                        .child(["A", "B", "C"][i]),
                );
            }
        }
        surface.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if let Some(p) = this.screen_bounds.offset(event.position) {
                    this.place(frame.original(p));
                    cx.notify();
                }
            }),
        )
    }
}

fn stroke(win: &mut Window, points: &[Point<Pixels>], color: crate::theme::Colour, width: f32) {
    crate::canvas::stroke(win, points, color, width)
}

fn button(keys: &WindowKeys, label: &'static str, cx: &mut App) -> Stateful<Div> {
    keys.control(label, label, cx)
        .px(crate::theme::SMALL_CONTROL_PAD_X)
        .py(crate::theme::SMALL_CONTROL_PAD_Y)
        .rounded(crate::theme::RADIUS_CONTROL)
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
        self.keys.frame("comparison-guides", &self.focus, Some("Guides")).size_full().p(crate::theme::CANVAS_WINDOW_PAD).flex().flex_col().gap(crate::theme::GAP_ROW).bg(rgb(crate::theme::SURFACE)).text_color(rgb(crate::theme::TEXT_GUIDES))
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
            .child(div().flex().justify_between().child(heading("guides-title", 1, "Pencil comparison").font_family(crate::theme::DISPLAY_FAMILY).text_3xl()).child(button(&self.keys, "Close", cx).on_click(cx.listener(|_,_,win,_|win.remove_window()))))
            .child(words("drawing-title", self.title.clone()))
            .when_some(image.clone(),|el,path|el.child(self.picture(path,panel,cx))
                .child(div().text_sm().child(words("image-hint", format!("{} The arrow keys move the cursor; Space marks a point.",if self.zoom{"Enlarged twice around your marks."}else{"The whole picture, as it was drawn."})))))
            .when(image.is_none()&&!retry,|el|el.child(words("paper-check", "Paper check. Choose one corner A and mark B and C on its two edges. Predict which span is longer before you measure.")))
            .when(self.phase==Phase::Mark,|el|el.child(group("predictions", "Your prediction").role(Role::RadioGroup).flex().flex_wrap().gap(crate::theme::GAP_ROW).children(PREDICTIONS.into_iter().enumerate().map(|(i,pred)|button(&self.keys, pred, cx).studio_choice(self.prediction==Some(pred)).when(self.prediction==Some(pred),|b|b.bg(rgb(crate::theme::GUIDE_PREDICTION_CHOSEN)).text_color(rgb(crate::theme::ON_SELECTED))).on_click(cx.listener(move|this,_,_,cx|{this.prediction=Some(PREDICTIONS[i]);cx.notify()})))))
                .child(div().flex().flex_wrap().gap(crate::theme::GAP_ROW).child(button(&self.keys, "Reveal check", cx).on_click(cx.listener(|this,_,_,cx|{this.reveal();cx.notify()}))).when(image.is_some(),|row|row.child(button(&self.keys, "Undo mark", cx).on_click(cx.listener(|this,_,_,cx|{this.marks.pop();cx.notify()})))) ))
            .when(self.phase==Phase::Shown,|el|el.when_some(self.prediction,|el,pred|el.child(words("prediction", format!("Your prediction • {pred}")))).when_some(self.result(),|el,result|el.child(words("result", result))).when(image.is_none(),|el|el.child(words("paper-procedure", "Put A at a plumb pencil held upright. Is B to the left or right? Transfer AB onto a paper strip, then compare AC in units of AB. Trace both rays meeting at A onto a corner of scrap to compare the angle."))).child(button(&self.keys, "Hide the check and repeat unaided", cx).on_click(cx.listener(|this,_,_,cx|{this.unaided();cx.notify()}))))
            .when(image.is_some()&&!retry,|el|el.child(button(&self.keys, "Change zoom", cx).on_click(cx.listener(|this,_,_,cx|{this.zoom();cx.notify()}))))
            // Announced whenever the guidance changes, after a mark, a reveal or a reset.
            .child(status("guide-message", self.message.clone()))
            .child(button(&self.keys, "Start again", cx).on_click(cx.listener(|this,_,_,cx|{this.reset();cx.notify()})))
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
