//! A test window for the canvas toolkit's ribbon stroke. It is not part of the studio and has
//! no learner-facing controls: it exists so the triangle ribbon can be seen on each desktop.
//!
//!     cargo run --locked --offline -p drawing-studio --example canvas_specimen
#[allow(dead_code)]
#[path = "../src/canvas.rs"]
mod canvas;
#[allow(dead_code)]
#[path = "../src/theme.rs"]
mod theme;

use canvas::{Layer, Sample, ribbon_triangles, stroke};
use gpui::{prelude::*, *};
use std::f32::consts::{PI, TAU};

/// A wave whose pressure swells from nothing to full and back.
fn wave(x0: f32, y0: f32, length: f32, amplitude: f32, steps: usize) -> Vec<Sample> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            Sample {
                x: x0 + length * t,
                y: y0 + amplitude * (t * TAU).sin(),
                pressure: (t * PI).sin(),
            }
        })
        .collect()
}

fn paint(bounds: Bounds<Pixels>, window: &mut Window) {
    let (x, y) = (f32::from(bounds.left()), f32::from(bounds.top()));
    let at = |a: f32, b: f32| point(px(a), px(b));
    let mut layer = Layer::default();
    // 1. A tapered wave, 0.5 to 14 px wide.
    layer.ribbon(
        &wave(x + 30., y + 40., 520., 24., 64),
        0.5,
        14.,
        theme::TEXT_TOOL,
    );
    // 2. The same wave sampled coarsely, 2 to 24 px, with its triangles outlined below.
    let coarse = wave(x + 30., y + 130., 520., 24., 12);
    layer.ribbon(&coarse, 2., 24., theme::TILE_FILL_EVEN);
    // 3. Hatching: six short strokes that press in and lift off.
    for i in 0..6 {
        let x0 = x + 40. + i as f32 * 26.;
        let line: Vec<_> = (0..=10)
            .map(|k| {
                let t = k as f32 / 10.;
                Sample {
                    x: x0 + 40. * t,
                    y: y + 290. - 70. * t,
                    pressure: (t * PI).sin(),
                }
            })
            .collect();
        layer.ribbon(&line, 0.5, 5., theme::GUIDE_CONSTRUCTION);
    }
    // 4. A ribbon at constant pressure above the fixed-width stroke the tools use.
    let even: Vec<_> = (0..=8)
        .map(|k| Sample {
            x: x + 300. + 30. * k as f32,
            y: y + 235.,
            pressure: 1.,
        })
        .collect();
    layer.ribbon(&even, 0., 6., theme::TERRAIN_ROUTE);
    layer.paint(window);
    for t in ribbon_triangles(&coarse, 2., 24.) {
        let [a, b, c] = t.map(|(u, v)| at(u, v));
        stroke(window, &[a, b, c, a], theme::GUIDE_REFERENCE, 0.75);
    }
    stroke(
        window,
        &[at(x + 300., y + 265.), at(x + 540., y + 265.)],
        theme::TERRAIN_ROUTE,
        6.,
    );
}

struct Specimen;

impl Render for Specimen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .bg(theme::rgb(theme::SURFACE))
            .text_color(theme::rgb(theme::TEXT_TOOL))
            .child(
                div()
                    .text_xl()
                    .child("Canvas toolkit specimen (test window)"),
            )
            .child(div().text_sm().child(
                "1 tapered ribbon. 2 the same wave sampled coarsely, triangles outlined. \
                 3 hatching. 4 constant-pressure ribbon above the fixed-width stroke.",
            ))
            .child(
                canvas(|_, _, _| (), |b, _, window, _| paint(b, window))
                    .w(px(580.))
                    .h(px(320.)),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Canvas toolkit specimen".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(640.), px(460.)),
                cx,
            ))),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(|_| Specimen))
            .expect("open the specimen window");
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
