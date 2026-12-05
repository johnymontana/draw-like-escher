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

/// Only the placed landmark snaps. The keyboard cursor remains free to cross a guide.
fn snap_to_axes(p: Pixel, marks: &[Pixel], tolerance: f64) -> Pixel {
    let closest = |value: f64, axis: fn(&Pixel) -> f64| {
        marks
            .iter()
            .map(axis)
            .filter(|v| (*v - value).abs() <= tolerance)
            .min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs()))
            .unwrap_or(value)
    };
    Pixel::new(closest(p.x, |m| m.x), closest(p.y, |m| m.y))
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Mark,
    Shown,
    Unaided,
}
pub(crate) struct Guide {
    focus: FocusHandle,
    keys: WindowKeys,
    image: Option<PathBuf>,
    reflect: bool,
    dimensions: Pixel,
    title: String,
    reference: Option<(PathBuf, String)>,
    fine: bool,
    snap: bool,
    marks: Vec<Pixel>,
    prediction: Option<&'static str>,
    phase: Phase,
    zoom: bool,
    anchor: Pixel,
    cursor: Pixel,
    screen_bounds: CachedBounds,
    message: String,
}

pub(crate) fn stage(
    image: Option<PathBuf>,
    reflect: bool,
    title: String,
    reference: Option<(PathBuf, String)>,
    keys: WindowKeys,
    cx: &mut App,
) -> Entity<Guide> {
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
    cx.new(|cx| Guide {
        focus: cx.focus_handle(),
        keys,
        image,
        reflect,
        dimensions,
        title,
        reference,
        fine: false,
        snap: false,
        marks: Vec::new(),
        prediction: None,
        phase: Phase::Mark,
        zoom: false,
        anchor: Pixel::new(dimensions.x / 2., dimensions.y / 2.),
        cursor: Pixel::new(dimensions.x / 2., dimensions.y / 2.),
        screen_bounds: CachedBounds::default(),
        message,
    })
}

impl Focusable for Guide {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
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
        let p = if self.snap {
            snap_to_axes(
                p,
                &self.marks,
                (self.dimensions.x.min(self.dimensions.y) * 0.006).max(1.),
            )
        } else {
            p
        };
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
    fn move_cursor(&mut self, movement: &MoveCursor) {
        if self.phase != Phase::Mark {
            return;
        }
        let step = if self.fine {
            1.
        } else {
            (self.dimensions.x.min(self.dimensions.y) / 50.).max(1.)
        };
        self.cursor.x = (self.cursor.x + f64::from(movement.0) * step).clamp(0., self.dimensions.x);
        self.cursor.y = (self.cursor.y + f64::from(movement.1) * step).clamp(0., self.dimensions.y);
    }

    fn precision_controls(&self, cx: &mut Context<Self>) -> Div {
        let stride = if self.fine {
            "One image pixel per arrow"
        } else {
            "Coarse steps"
        };
        let snap = if self.snap {
            "Snap to earlier marks’ horizontal and vertical lines"
        } else {
            "Free placement"
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .child(
                button(&self.keys, "Fine steps", cx)
                    .studio_pressed(self.fine)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.fine = !this.fine;
                        this.focus.focus(window, cx);
                        cx.notify();
                    })),
            )
            .child(
                button(&self.keys, "Snap alignments", cx)
                    .studio_pressed(self.snap)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.snap = !this.snap;
                        this.focus.focus(window, cx);
                        cx.notify();
                    })),
            )
            .child(words("guide-precision", format!("{stride} · {snap}")))
    }

    fn result_panel(&self, result: String) -> Div {
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_BLOCK);
        if let Some((path, alt)) = &self.reference {
            row = row.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(crate::theme::GAP_TIGHT)
                    .child(heading("guide-reference-title", 2, "Lesson reference").text_sm())
                    .child(
                        div()
                            .id("guide-reference")
                            .role(Role::Image)
                            .aria_label(alt.clone())
                            .relative()
                            .w(crate::theme::EDITION_TILE_WIDTH)
                            .max_w_full()
                            .h(crate::theme::PINNED_PHOTO_HEIGHT)
                            .child(
                                img(path.clone())
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full()
                                    .object_fit(ObjectFit::Contain),
                            ),
                    ),
            );
        }
        row.child(
            div()
                .flex_1()
                .min_w(crate::theme::PAPER_PAGE_WIDTH)
                .child(heading("guide-drawing-result", 2, "Measured on your drawing").text_sm())
                .child(words("result", result))
                .child(div().text_sm().child("Ratio rounded to the nearest 0.01.")),
        )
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
                let ring: Vec<_> = match index {
                    0 => (0..=16)
                        .map(|i| {
                            let a = i as f32 * std::f32::consts::TAU / 16.;
                            p + point(px(6. * a.cos()), px(6. * a.sin()))
                        })
                        .collect(),
                    1 => [(-5., -5.), (5., -5.), (5., 5.), (-5., 5.), (-5., -5.)]
                        .map(|(x, y)| p + point(px(x), px(y)))
                        .to_vec(),
                    _ => [(0., -7.), (6., 5.), (-6., 5.), (0., -7.)]
                        .map(|(x, y)| p + point(px(x), px(y)))
                        .to_vec(),
                };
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
            crate::handedness::raster(path, self.reflect),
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
            cx.listener(move |this, event: &MouseDownEvent, win, cx| {
                if let Some(p) = this.screen_bounds.offset(event.position) {
                    this.place(frame.original(p));
                    this.focus.focus(win, cx);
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

const PAPER_CHECK: &str = "Paper check. Choose one corner A and mark B and C on its two edges. Predict which span is longer before you measure.";

const PAPER_PROCEDURE: &str = "Put A at a plumb pencil held upright. Is B to the left or right? Transfer AB onto a paper strip, then compare AC in units of AB. Trace both rays meeting at A onto a corner of scrap to compare the angle.";

impl crate::tool_reading::ReadableTool for Guide {
    fn reading(&self, _: &App) -> crate::tool_reading::ToolReading {
        let mut page = crate::tool_reading::ToolReading::new("Measure a proportion");
        page.paragraph(&self.title);
        page.paragraph(&self.message);
        if self.phase == Phase::Unaided {
            page.paragraph(
                "Repeat on paper. Start again when you are ready for another prediction.",
            );
            return page;
        }
        if let Some(path) = &self.image {
            page.oriented_image(path, "Drawing for the landmark check", self.reflect);
            page.paragraph(self.describe());
            page.paragraph(if self.zoom {
                "Enlarged twice around your marks."
            } else {
                "Whole drawing."
            });
            if self.phase == Phase::Mark {
                page.paragraph(format!(
                    "{} cursor steps. Snap to earlier marks’ axes {}.",
                    if self.fine { "Fine" } else { "Normal" },
                    if self.snap { "on" } else { "off" }
                ));
            }
        } else {
            page.paragraph(PAPER_CHECK);
        }
        if let Some(prediction) = self.prediction {
            page.paragraph(format!("Your prediction: {prediction}."));
        }
        match self.phase {
            Phase::Mark => page.paragraph(format!(
                "Predict before revealing the check. Choices: {}.",
                PREDICTIONS.join(", ")
            )),
            Phase::Shown => {
                if let Some(result) = self.result() {
                    page.heading("Measured on your drawing");
                    page.paragraph(result);
                    if let Some((path, alt)) = &self.reference {
                        page.image(path, alt);
                    }
                } else if self.image.is_none() {
                    page.paragraph(PAPER_PROCEDURE);
                }
                page.paragraph("Hide the check and repeat unaided.");
            }
            Phase::Unaided => unreachable!(),
        }
        page
    }
}

impl Render for Guide {
    fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let image = self.image.clone();
        let panel = Pixel::new(
            (f64::from(crate::player::framed_room_width(win))
                - 2. * f64::from(crate::theme::CANVAS_WINDOW_PAD.0 * f32::from(win.rem_size()))
                - 4.)
                .max(96.),
            (f64::from(f32::from(win.viewport_size().height)) * 0.47).clamp(150., 460.),
        );
        let retry = self.phase == Phase::Unaided;
        self.keys
            .embedded_frame("comparison-guides", &self.focus, Some("Guides"))
            .size_full()
            .p(crate::theme::CANVAS_WINDOW_PAD)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .bg(rgb(crate::theme::SURFACE))
            .text_color(rgb(crate::theme::TEXT_GUIDES))
            .on_action(cx.listener(|this, _: &ToggleZoom, _, cx| {
                this.zoom();
                cx.notify()
            }))
            .on_action(cx.listener(|this, _: &MarkPoint, _, cx| {
                this.place(this.cursor);
                cx.notify()
            }))
            .on_action(cx.listener(|this, _: &CheckWork, _, cx| {
                this.reveal();
                cx.notify()
            }))
            .on_action(cx.listener(|this, _: &RepeatUnaided, _, cx| {
                this.unaided();
                cx.notify()
            }))
            .on_action(cx.listener(|this, _: &StartAgain, _, cx| {
                this.reset();
                cx.notify()
            }))
            .on_action(cx.listener(|this, _: &UndoMark, _, cx| {
                if this.phase == Phase::Mark {
                    this.marks.pop();
                    cx.notify()
                }
            }))
            .on_action(cx.listener(|this, choice: &Predict, _, cx| {
                if this.phase == Phase::Mark {
                    this.prediction = Some(PREDICTIONS[choice.0]);
                    cx.notify()
                }
            }))
            .on_action(cx.listener(|this, step: &MoveCursor, _, cx| {
                this.move_cursor(step);
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        heading("guides-title", 1, "Measure a proportion")
                            .font_family(crate::theme::DISPLAY_FAMILY)
                            .text_3xl(),
                    )
                    .child(button(&self.keys, "Close", cx).on_click(|_, win, cx| {
                        win.dispatch_action(Box::new(crate::keymap::Dismiss), cx)
                    })),
            )
            .child(words("drawing-title", self.title.clone()))
            .when_some(image.clone(), |el, path| {
                el.child(self.picture(path, panel, cx))
                    .child(div().text_sm().child(words(
                        "image-hint",
                        format!(
                            "{} The arrow keys move the cursor; Space marks a point.",
                            if self.zoom {
                                "Enlarged twice around your marks."
                            } else {
                                "The whole picture, as it was drawn."
                            }
                        ),
                    )))
            })
            .when(image.is_none() && !retry, |el| {
                el.child(words("paper-check", PAPER_CHECK))
            })
            .when(self.phase == Phase::Mark && image.is_some(), |el| {
                el.child(self.precision_controls(cx))
            })
            .when(self.phase == Phase::Mark, |el| {
                el.child(
                    group("predictions", "Your prediction")
                        .role(Role::RadioGroup)
                        .flex()
                        .flex_wrap()
                        .gap(crate::theme::GAP_ROW)
                        .children(PREDICTIONS.into_iter().enumerate().map(|(i, pred)| {
                            button(&self.keys, pred, cx)
                                .studio_choice(self.prediction == Some(pred))
                                .when(self.prediction == Some(pred), |b| {
                                    b.bg(rgb(crate::theme::GUIDE_PREDICTION_CHOSEN))
                                        .text_color(rgb(crate::theme::ON_SELECTED))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.prediction = Some(PREDICTIONS[i]);
                                    cx.notify()
                                }))
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(crate::theme::GAP_ROW)
                        .child(button(&self.keys, "Reveal check", cx).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.reveal();
                                cx.notify()
                            },
                        )))
                        .when(image.is_some(), |row| {
                            row.child(button(&self.keys, "Undo mark", cx).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.marks.pop();
                                    cx.notify()
                                },
                            )))
                        }),
                )
            })
            .when(self.phase == Phase::Shown, |el| {
                el.when_some(self.prediction, |el, pred| {
                    el.child(words("prediction", format!("Your prediction • {pred}")))
                })
                .when_some(self.result(), |el, result| {
                    el.child(self.result_panel(result))
                })
                .when(image.is_none(), |el| {
                    el.child(words("paper-procedure", PAPER_PROCEDURE))
                })
                .child(
                    button(&self.keys, "Hide the check and repeat unaided", cx).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.unaided();
                            cx.notify()
                        }),
                    ),
                )
            })
            .when(image.is_some() && !retry, |el| {
                el.child(button(&self.keys, "Change zoom", cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.zoom();
                        cx.notify()
                    },
                )))
            })
            // Announced whenever the guidance changes, after a mark, a reveal or a reset.
            .child(status("guide-message", self.message.clone()))
            .child(
                button(&self.keys, "Start again", cx).on_click(cx.listener(|this, _, _, cx| {
                    this.reset();
                    cx.notify()
                })),
            )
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
    fn snapping_uses_nearest_aligned_coordinates_within_tolerance() {
        let marks = [Pixel::new(50., 70.), Pixel::new(130., 109.)];
        assert_eq!(
            super::snap_to_axes(Pixel::new(52., 110.), &marks, 3.),
            Pixel::new(50., 109.)
        );
        assert_eq!(
            super::snap_to_axes(Pixel::new(62., 83.), &marks, 3.),
            Pixel::new(62., 83.)
        );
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
