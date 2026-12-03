//! Accessibility spike, option C: one lesson step and the record form on
//! egui/eframe 0.38 (AccessKit enabled by eframe's default features). Text is
//! hard-coded from the mug lesson; nothing is saved to disk.

use eframe::egui::{self, accesskit};

const LESSON: &str = "The shape inside a handle";
const TOTAL: usize = 11;
const STEPS: [(&str, &str, &str, &str); 3] = [
    (
        "Practice · 3 minutes",
        "Stand a mug on the table so you can see through the handle",
        "Divide a page into four spaces. Draw the mug in the first space and keep that drawing.",
        "Upright matte mug with a right-hand handle. The pale tabletop shows through its sloping handle opening.",
    ),
    (
        "Worked example · 30 seconds",
        "Look at the small patch of tabletop you can see through the handle",
        "Trace its boundary in the air. Pause here as long as you like.",
        "The complete mug places the empty handle opening next to the right wall of the cup.",
    ),
    (
        "Worked example · 1 minute",
        "On the second part of your page, mark the highest and lowest edges of the opening",
        "Place a third dot at the side where the gap is widest. Use your own mug to choose their positions.",
        "Three dark dots mark the highest edge, lowest edge and right side of the widest span.",
    ),
];

static OBSERVE_PNG: &[u8] = include_bytes!("../../../../content/studio/mug/art/observe.png");

struct Spike {
    step: usize,
    page: String,
    note: String,
    status: String,
    texture: egui::TextureHandle,
}

impl Spike {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let decoded = image::load_from_memory(OBSERVE_PNG).expect("bundled PNG").to_rgba8();
        let size = [decoded.width() as usize, decoded.height() as usize];
        let pixels = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
        Self {
            step: 1,
            page: "1".into(),
            note: String::new(),
            status: String::new(),
            texture: cc.egui_ctx.load_texture("observe", pixels, Default::default()),
        }
    }
}

/// egui labels are AccessKit `Label` nodes; a heading needs its role set by hand.
fn heading(ui: &mut egui::Ui, text: &str, level: usize, size: f32) {
    let r = ui.label(egui::RichText::new(text).size(size).strong());
    ui.ctx().accesskit_node_builder(r.id, |n| {
        n.set_role(accesskit::Role::Heading);
        n.set_level(level);
    });
}

/// egui has no live-region widget; the AccessKit node of a label can be marked live.
fn live_label(ui: &mut egui::Ui, text: &str) {
    let r = ui.label(text);
    ui.ctx().accesskit_node_builder(r.id, |n| n.set_live(accesskit::Live::Polite));
}

impl eframe::App for Spike {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let (kind, headline, prompt, alt) = STEPS[self.step];
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.columns(2, |cols| {
                let ui = &mut cols[0];
                heading(ui, LESSON, 1, 18.0);
                live_label(ui, &format!("Step {} of {TOTAL} · {kind}", self.step + 1));
                heading(ui, headline, 2, 24.0);
                ui.label(prompt);
                ui.add(egui::Image::from_texture(&self.texture).max_width(400.0).alt_text(alt));
                ui.horizontal(|ui| {
                    if ui.add_enabled(self.step > 0, egui::Button::new("Back")).clicked() {
                        self.step -= 1;
                    }
                    if ui.button("Next").clicked() {
                        self.step = (self.step + 1).min(STEPS.len() - 1);
                    }
                });

                let ui = &mut cols[1];
                heading(ui, "Record your drawing", 2, 20.0);
                let l = ui.label("Notebook page");
                ui.add(egui::TextEdit::singleline(&mut self.page)).labelled_by(l.id);
                let l = ui.label("One thing you noticed (optional)");
                ui.add(egui::TextEdit::singleline(&mut self.note).hint_text("Optional")).labelled_by(l.id);
                if ui.button("Choose photo…").clicked() {
                    self.status = "The prototype does not open the file dialog.".into();
                }
                if ui.button("Save").clicked() {
                    let note = if self.note.trim().is_empty() {
                        "no observation".to_string()
                    } else {
                        format!("“{}”", self.note)
                    };
                    self.status = format!("Saved {LESSON}, page {}, {note}.", self.page);
                }
                live_label(ui, &self.status);
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Drawing Studio spike C (egui 0.38)")
            .with_inner_size([940.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native("a11y-spike-egui", options, Box::new(|cc| Ok(Box::new(Spike::new(cc)))))
}
