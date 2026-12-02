use crate::model::Sample;
use chrono::NaiveDate;
use gpui::{prelude::*, *};

pub fn burndown(samples: &[Sample]) -> Div {
    let mut card = super::ui::card()
        .child(super::ui::heading("Burndown"))
        .child(super::ui::caption(
            "Remaining issues at the last observation each UTC day",
        ));
    let points: Vec<_> = samples
        .iter()
        .filter_map(|s| {
            NaiveDate::parse_from_str(&s.day, "%Y-%m-%d")
                .ok()
                .map(|d| (d, s.remaining))
        })
        .collect();
    let (Some(&(start, _)), Some(&(end, latest))) = (points.first(), points.last()) else {
        return card.child("No recorded observations yet.");
    };
    let max = points.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
    let days = (end - start).num_days().max(1) as f32;
    let plot = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = (f32::from(bounds.size.width) - 8.).max(0.);
            let height = (f32::from(bounds.size.height) - 8.).max(0.);
            let pos = |x: f32, y: f32| {
                point(
                    bounds.origin.x + px(4. + width * x),
                    bounds.origin.y + px(4. + height * y),
                )
            };
            let mut grid = PathBuilder::stroke(px(1.));
            for y in [0., 0.5, 1.] {
                grid.move_to(pos(0., y));
                grid.line_to(pos(1., y));
            }
            if let Ok(path) = grid.build() {
                window.paint_path(path, rgb(0xdadfdc));
            }
            let mut line = PathBuilder::stroke(px(2.5));
            for (idx, (day, remaining)) in points.iter().enumerate() {
                let p = pos(
                    (*day - start).num_days() as f32 / days,
                    1. - *remaining as f32 / max as f32,
                );
                if idx == 0 {
                    line.move_to(p);
                } else {
                    line.line_to(p);
                }
                window.paint_quad(fill(
                    Bounds::new(point(p.x - px(2.), p.y - px(2.)), size(px(4.), px(4.))),
                    rgb(0x176956),
                ));
            }
            if points.len() > 1 {
                if let Ok(path) = line.build() {
                    window.paint_path(path, rgb(0x176956));
                }
            }
        },
    )
    .w_full()
    .h(px(118.));
    card = card
        .child(super::ui::caption(format!("{max} issues")))
        .child(plot)
        .child(
            div()
                .flex()
                .justify_between()
                .child(super::ui::caption(start.to_string()))
                .child(super::ui::caption(format!(
                    "{end}    ·    {latest} remaining"
                ))),
        );
    card
}
