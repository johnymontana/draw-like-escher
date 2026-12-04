//! The page corners chosen for a photo on the record form: the edges the studio found, four
//! corners the learner marks by keyboard or pointer, or the photo kept as taken. The library
//! straightens the photo to the chosen corners once the drawing is saved.
use std::path::{Path, PathBuf};
use studio_library::PageCorners;
use studio_library::straighten::{Detection, PagePhoto};

/// The corners in the order the learner marks them, which is also the library's order.
pub(super) const CORNER_NAMES: [&str; 4] = ["Top left", "Top right", "Bottom right", "Bottom left"];

/// What the saved photo becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    /// Straightened to the edges the studio found.
    Found,
    /// Straightened to the corners the learner marked.
    Marked,
    /// Kept as taken, not straightened.
    AsTaken,
}

/// Where a corner moves on one press of Move: a hundredth of the photo's long side, or a
/// five-hundredth with small steps on.
const STEP: f64 = 0.01;
const SMALL_STEP: f64 = 0.002;
/// Where the corners start when nothing was found: a page inset this far from each edge.
const START_INSET: f64 = 0.1;

pub(super) struct PageMarks {
    /// The photo these marks belong to; a photo chosen later starts over.
    pub photo: PathBuf,
    pub preview: Option<std::sync::Arc<gpui::Image>>,
    orientation: image::metadata::Orientation,
    pub width: u32,
    pub height: u32,
    found: Option<PageCorners>,
    decline: Option<&'static str>,
    pub corners: [[f64; 2]; 4],
    /// The corner that Move and a click on the photo place.
    pub selected: usize,
    pub choice: Choice,
    pub small_steps: bool,
    /// Feedback about the last nudge that reached or tried to cross an edge.
    edge_note: Option<String>,
}

impl PageMarks {
    /// Straighten to the found edges when there are some; otherwise keep the photo as taken
    /// until the learner marks it.
    pub fn new(photo: PathBuf, examined: PagePhoto) -> Self {
        let (w, h) = (f64::from(examined.width), f64::from(examined.height));
        let inset = [
            [w * START_INSET, h * START_INSET],
            [w * (1. - START_INSET), h * START_INSET],
            [w * (1. - START_INSET), h * (1. - START_INSET)],
            [w * START_INSET, h * (1. - START_INSET)],
        ];
        let (found, decline) = match examined.detection {
            Detection::Found(corners) => (Some(corners), None),
            Detection::Declined(why) => (None, Some(why.reason())),
        };
        Self {
            photo,
            preview: None,
            orientation: examined.orientation,
            width: examined.width,
            height: examined.height,
            found,
            decline,
            corners: found.map_or(inset, |c| c.points),
            selected: 0,
            choice: if found.is_some() {
                Choice::Found
            } else {
                Choice::AsTaken
            },
            small_steps: false,
            edge_note: None,
        }
    }

    pub fn is_for(&self, photo: &Path) -> bool {
        self.photo == photo
    }

    pub fn has_found_edges(&self) -> bool {
        self.found.is_some()
    }

    pub fn use_found(&mut self) {
        if let Some(found) = self.found {
            self.corners = found.points;
            self.choice = Choice::Found;
        }
    }

    /// Start marking from the corners shown now, with the top left corner selected.
    pub fn mark(&mut self) {
        self.select(0);
    }

    pub fn keep_as_taken(&mut self) {
        self.choice = Choice::AsTaken;
    }

    pub fn select(&mut self, corner: usize) {
        self.choice = Choice::Marked;
        self.selected = corner % 4;
        self.edge_note = None;
    }

    pub fn toggle_small_steps(&mut self) {
        self.small_steps = !self.small_steps;
    }

    /// Move the selected corner by one step left (-1), right (1), up (-1) or down (1).
    pub fn nudge(&mut self, dx: i32, dy: i32) {
        let step = f64::from(self.width.max(self.height))
            * if self.small_steps { SMALL_STEP } else { STEP };
        let [x, y] = self.corners[self.selected];
        self.set(x + f64::from(dx) * step, y + f64::from(dy) * step);
        let [new_x, new_y] = self.corners[self.selected];
        let edge = match (dx, dy) {
            (-1, 0) if new_x == 0. => "left",
            (1, 0) if new_x == f64::from(self.width) => "right",
            (0, -1) if new_y == 0. => "top",
            (0, 1) if new_y == f64::from(self.height) => "bottom",
            _ => return,
        };
        self.edge_note = Some(if [x, y] == [new_x, new_y] {
            format!("Already at the {edge} edge.")
        } else {
            format!("Reached the {edge} edge.")
        });
    }

    /// Put the selected corner where the learner clicked, in the photo's pixels, and select
    /// the next corner, so four clicks mark the page in reading order.
    pub fn place(&mut self, x: f64, y: f64) {
        self.set(x, y);
        self.selected = (self.selected + 1) % 4;
    }

    fn set(&mut self, x: f64, y: f64) {
        self.choice = Choice::Marked;
        self.edge_note = None;
        self.corners[self.selected] = [
            x.clamp(0., f64::from(self.width)),
            y.clamp(0., f64::from(self.height)),
        ];
    }

    /// Why the marked corners cannot straighten the photo, if they cannot.
    pub fn problem(&self) -> Option<&'static str> {
        (self.choice != Choice::AsTaken
            && self.as_corners().validate(self.width, self.height).is_err())
        .then_some(
            "These corners do not outline a page. Place them at the page's top left, top right, bottom right and bottom left, or keep the photo as taken.",
        )
    }

    fn as_corners(&self) -> PageCorners {
        PageCorners {
            points: self.corners,
        }
    }

    /// The corners to straighten the saved photo to, if any.
    pub fn to_save(&self) -> Option<PageCorners> {
        (self.choice != Choice::AsTaken && self.problem().is_none()).then(|| {
            studio_library::raster_corners(
                self.as_corners(),
                self.width,
                self.height,
                self.orientation,
            )
        })
    }

    /// Text of the live region. A repaint at the same position keeps the same announcement.
    pub fn summary(&self) -> String {
        match self.choice {
            Choice::Found => {
                "The studio found the page's edges. Saving straightens the photo to them, so it lines up with your other pages.".into()
            }
            Choice::AsTaken => match self.decline {
                Some(why) => format!(
                    "{why} The photo is kept as taken. Mark the corners to straighten it."
                ),
                None => "The photo is kept as taken.".into(),
            },
            Choice::Marked => {
                let [x, y] = self.corners[self.selected];
                let percent = |value: f64, extent: u32| {
                    let tenths = (value * 1000. / f64::from(extent)).round();
                    (tenths / 10.).to_string()
                };
                let mut position = format!(
                    "{} corner. {}% from the left, {}% from the top.",
                    CORNER_NAMES[self.selected], percent(x, self.width), percent(y, self.height),
                );
                if let Some(note) = &self.edge_note {
                    position.push(' ');
                    position.push_str(note);
                }
                position
            }
        }
    }

    /// The text alternative of the photo with its corners drawn on it.
    pub fn describe(&self) -> String {
        match self.choice {
            Choice::AsTaken => "Photo of your page, kept as taken".into(),
            Choice::Found => "Photo of your page with the edges the studio found outlined".into(),
            Choice::Marked => format!(
                "Photo of your page with your four corners outlined; {} corner selected",
                CORNER_NAMES[self.selected].to_lowercase()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use studio_library::straighten::Decline;

    fn found() -> PagePhoto {
        PagePhoto {
            width: 1000,
            height: 800,
            orientation: image::metadata::Orientation::NoTransforms,
            detection: Detection::Found(PageCorners {
                points: [[200., 100.], [800., 120.], [780., 700.], [220., 690.]],
            }),
        }
    }

    fn declined() -> PagePhoto {
        PagePhoto {
            width: 1000,
            height: 800,
            orientation: image::metadata::Orientation::NoTransforms,
            detection: Detection::Declined(Decline::LowContrast),
        }
    }

    #[test]
    fn found_edges_are_used_until_the_learner_chooses_otherwise() {
        let mut marks = PageMarks::new("/p.jpg".into(), found());
        assert_eq!(marks.choice, Choice::Found);
        assert!(marks.has_found_edges());
        assert_eq!(marks.to_save().unwrap().points[0], [200., 100.]);
        marks.keep_as_taken();
        assert_eq!(marks.to_save(), None);
        assert_eq!(marks.summary(), "The photo is kept as taken.");
        marks.use_found();
        assert_eq!(marks.choice, Choice::Found);
        assert!(marks.to_save().is_some());
        assert!(marks.is_for(Path::new("/p.jpg")));
        assert!(!marks.is_for(Path::new("/q.jpg")));
    }

    #[test]
    fn a_declined_photo_is_kept_as_taken_and_says_why() {
        let marks = PageMarks::new("/p.jpg".into(), declined());
        assert_eq!(marks.choice, Choice::AsTaken);
        assert!(!marks.has_found_edges());
        assert_eq!(marks.to_save(), None);
        assert!(
            marks
                .summary()
                .starts_with("The page and the surface around it are too close in tone")
        );
        assert!(
            marks
                .summary()
                .ends_with("Mark the corners to straighten it.")
        );
        // Marking starts from a page inset from the photo's edges, which is already valid.
        let mut marks = marks;
        marks.mark();
        assert_eq!(marks.corners[0], [100., 80.]);
        assert_eq!(marks.to_save().unwrap().points[2], [900., 720.]);
    }

    #[test]
    fn keyboard_moves_the_selected_corner_in_steps_and_small_steps() {
        let mut marks = PageMarks::new("/p.jpg".into(), found());
        marks.select(1);
        assert_eq!(marks.choice, Choice::Marked);
        marks.nudge(1, 0);
        assert_eq!(marks.corners[1], [810., 120.]);
        marks.toggle_small_steps();
        marks.nudge(0, -1);
        assert_eq!(marks.corners[1], [810., 118.]);
        // A corner never leaves the photo.
        marks.toggle_small_steps();
        for _ in 0..50 {
            marks.nudge(1, -1);
        }
        assert_eq!(marks.corners[1], [1000., 0.]);
        assert!(marks.to_save().is_some());
        assert!(
            marks
                .summary()
                .starts_with("Top right corner. 100% from the left, 0% from the top.")
        );
        assert!(marks.describe().ends_with("top right corner selected"));
        // Selection wraps to the four corners.
        marks.select(6);
        assert_eq!(marks.selected, 2);
    }

    #[test]
    fn spoken_positions_distinguish_small_steps_clamping_and_stopping_on_every_edge() {
        let mut marks = PageMarks::new("/p.jpg".into(), declined());
        for (index, expected) in [
            "Top left corner. 10% from the left, 10% from the top.",
            "Top right corner. 90% from the left, 10% from the top.",
            "Bottom right corner. 90% from the left, 90% from the top.",
            "Bottom left corner. 10% from the left, 90% from the top.",
        ]
        .iter()
        .enumerate()
        {
            marks.select(index);
            assert_eq!(&marks.summary(), expected);
        }
        marks.toggle_small_steps();
        marks.nudge(1, 0);
        assert!(marks.summary().contains("10.2% from the left"));
        marks.nudge(1, 0);
        assert!(marks.summary().contains("10.4% from the left"));
        marks.nudge(0, -1);
        assert!(marks.summary().contains("89.8% from the top"));
        for (index, point, dx, dy, edge) in [
            (0, [0.5, 80.], -1, 0, "left"),
            (1, [999.5, 80.], 1, 0, "right"),
            (2, [900., 799.5], 0, 1, "bottom"),
            (3, [100., 0.5], 0, -1, "top"),
        ] {
            marks.select(index);
            marks.set(point[0], point[1]);
            marks.nudge(dx, dy);
            assert!(
                marks
                    .summary()
                    .ends_with(&format!("Reached the {edge} edge."))
            );
            marks.nudge(dx, dy);
            let stopped = marks.summary();
            assert!(stopped.ends_with(&format!("Already at the {edge} edge.")));
            marks.nudge(dx, dy);
            assert_eq!(marks.summary(), stopped);
            marks.nudge(-dx, -dy);
            assert!(!marks.summary().contains("edge."));
        }
    }

    #[test]
    fn four_clicks_mark_the_page_in_reading_order() {
        let mut marks = PageMarks::new("/p.jpg".into(), declined());
        marks.mark();
        for (x, y) in [(150., 90.), (850., 80.), (880., 760.), (120., 740.)] {
            marks.place(x, y);
        }
        assert_eq!(marks.selected, 0);
        assert_eq!(
            marks.to_save().unwrap().points,
            [[150., 90.], [850., 80.], [880., 760.], [120., 740.]]
        );
        // Clicking outside the photo puts the corner on its edge.
        marks.place(-40., 900.);
        assert_eq!(marks.corners[0], [0., 800.]);
    }

    #[test]
    fn crossed_corners_are_refused_with_a_plain_reason_and_nothing_is_saved_for_them() {
        let mut marks = PageMarks::new("/p.jpg".into(), found());
        marks.select(0);
        marks.place(900., 750.);
        assert_eq!(marks.to_save(), None);
        let problem = marks.problem().unwrap();
        assert!(problem.starts_with("These corners do not outline a page."));
        assert!(marks.summary().starts_with("Top right corner."));
        // Keeping the photo as taken is always possible.
        marks.keep_as_taken();
        assert_eq!(marks.problem(), None);
    }

    #[test]
    fn every_learner_facing_sentence_is_plain() {
        let mut marks = PageMarks::new("/p.jpg".into(), declined());
        let mut texts = vec![marks.summary(), marks.describe()];
        marks.use_found();
        marks.mark();
        texts.extend([marks.summary(), marks.describe()]);
        let mut found = PageMarks::new("/p.jpg".into(), found());
        texts.extend([found.summary(), found.describe()]);
        found.select(0);
        found.place(999., 799.);
        texts.push(found.summary());
        for text in texts {
            assert!(!text.contains("px") && !text.contains(".jpg"), "{text}");
            assert!(!text.trim().is_empty());
        }
    }
}
