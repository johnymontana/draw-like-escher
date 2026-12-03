//! Accessibility spike, option B: one lesson step and the record form on the
//! newest GPUI that builds here (gpui-pre 0.3.15, a crates.io snapshot of
//! zed@a36d485) with gpui-component 0.12.0. Text is hard-coded from the mug
//! lesson; nothing is saved to disk.

use std::sync::Arc;

use gpui::{
    App, Context, Entity, FontWeight, Image, ImageFormat, IntoElement, Render, Role,
    SharedString, Window, WindowBounds, WindowOptions, div, img, prelude::*, px, rgb, size, text,
};
use gpui_component::{
    Root,
    input::{Input, InputState},
    live_region::LiveRegion,
};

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
    page: Entity<InputState>,
    note: Entity<InputState>,
    status: SharedString,
    image: Arc<Image>,
}

impl Spike {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            step: 1,
            page: cx.new(|cx| InputState::new(window, cx).default_value("1")),
            note: cx.new(|cx| InputState::new(window, cx).placeholder("Optional")),
            status: SharedString::default(),
            image: Arc::new(Image::from_bytes(ImageFormat::Png, OBSERVE_PNG.to_vec())),
        }
    }

    fn go(&mut self, delta: isize, cx: &mut Context<Self>) {
        let next = (self.step as isize + delta).clamp(0, STEPS.len() as isize - 1) as usize;
        if next != self.step {
            self.step = next;
            cx.notify();
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let page = self.page.read(cx).value();
        let note = self.note.read(cx).value();
        let note = if note.trim().is_empty() { "no observation".into() } else { format!("“{note}”") };
        self.status = format!("Saved {LESSON}, page {page}, {note}.").into();
        cx.notify();
    }
}

fn button(id: &'static str, label: &'static str) -> gpui::Stateful<gpui::Div> {
    disabled_button(id, label, false)
}

/// GPUI has no `aria_disabled`; the raw AccessKit node is reachable through
/// `a11y_synthetic_children`, which lets the element mark itself disabled.
fn disabled_button(id: &'static str, label: &'static str, disabled: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .when(disabled, |d| d.a11y_synthetic_children(|b| b.parent_node().set_disabled()).opacity(0.4))
        .role(Role::Button)
        .aria_label(label)
        .focusable()
        .tab_stop(true)
        .px_4()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(rgb(0x8a8a80))
        .cursor_pointer()
        .child(label)
}

impl Render for Spike {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (kind, headline, prompt, alt) = STEPS[self.step];
        let position = format!("Step {} of {TOTAL}", self.step + 1);
        div()
            .id("root")
            .role(Role::Application)
            .aria_label("Drawing Studio spike")
            .size_full()
            .flex()
            .flex_row()
            .gap_6()
            .p_6()
            .bg(rgb(0xf6f3ee))
            .text_color(rgb(0x1f2a24))
            .child(
                div()
                    .id("lesson")
                    .role(Role::Group)
                    .aria_label("Lesson step")
                    .w(px(420.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(div().id("lesson-title").role(Role::Heading).aria_level(1).child(text!(LESSON)))
                    .child(
                        LiveRegion::new("step-position", format!("{position} · {kind}"))
                            .text_color(rgb(0x3d6b4f)),
                    )
                    .child(
                        div()
                            .id("headline")
                            .role(Role::Heading)
                            .aria_level(2)
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .child(text!(headline)),
                    )
                    .child(div().id("prompt").w(px(420.)).child(text!(prompt)))
                    .child(
                        div()
                            .id("figure")
                            .role(Role::Image)
                            .aria_label(alt)
                            .w(px(420.))
                            .h(px(250.))
                            .child(img(self.image.clone()).size_full()),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(disabled_button("back", "Back", self.step == 0).on_click(cx.listener(|this, _, _, cx| this.go(-1, cx))))
                            .child(button("next", "Next").on_click(cx.listener(|this, _, _, cx| this.go(1, cx)))),
                    ),
            )
            .child(
                div()
                    .id("record")
                    .role(Role::Form)
                    .aria_label("Record your drawing")
                    .w(px(420.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(div().id("record-title").role(Role::Heading).aria_level(2).child(text!("Record your drawing")))
                    .child(text!("Notebook page"))
                    .child(Input::new(&self.page).aria_label("Notebook page"))
                    .child(text!("One thing you noticed (optional)"))
                    .child(Input::new(&self.note).aria_label("One thing you noticed (optional)"))
                    .child(button("photo", "Choose photo…").on_click(cx.listener(|this, _, _, cx| {
                        this.status = "The prototype does not open the file dialog.".into();
                        cx.notify();
                    })))
                    .child(button("save", "Save").on_click(cx.listener(|this, _, _, cx| this.save(cx))))
                    .child(LiveRegion::new("save-status", self.status.clone())),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        gpui_component::init(cx);
        let bounds = gpui::Bounds::centered(None, size(px(940.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Drawing Studio spike B (gpui-pre 0.3.15)".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| Spike::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
        .unwrap();
    });
}
