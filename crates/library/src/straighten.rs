//! Straightened, scale-matched copies of page photos.
//!
//! GPUI cannot rotate or warp an image, and two phone photos of one page rarely line up.
//! The studio therefore straightens a photo once, at import, from four page corners that
//! the learner accepts from [`detect`] or marks by hand. The original stays the record:
//! the graph keeps the corners on its Media node, and the derivative under
//! `media/straightened/` is rebuilt from the original and those corners whenever it is
//! missing, so a backup never needs it.
use crate::{MediaRef, media_path};
use anyhow::{Context, Result, ensure};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ColorType, DynamicImage, GenericImageView, GrayImage, ImageReader, RgbImage};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Long side of every straightened page in pixels. Two photos of one sheet straighten to
/// the same size, whatever the distance they were taken from, so they overlay directly.
pub const STRAIGHTENED_LONG_SIDE: u32 = 1600;
const QUALITY: u8 = 90;
/// Detection works on a copy at most this large on its longest side.
const DETECT_SIDE: u32 = 768;
/// Common sheet shapes as long side over short side: square, 8 by 10 inches, US Letter,
/// 3 by 4, the A series, 2 by 3 and US Tabloid. A measured shape this close to one of
/// them is taken to be that sheet, so the small error of a measurement never makes two
/// photos of one sheet differ in size.
const SHEETS: [f64; 7] = [
    1.0,
    1.25,
    11.0 / 8.5,
    4.0 / 3.0,
    std::f64::consts::SQRT_2,
    1.5,
    17.0 / 11.0,
];
const SHEET_TOLERANCE: f64 = 0.012;

type Point = [f64; 2];

/// The four corners of the page in a photo: top left, top right, bottom right and bottom
/// left as the learner reads the page, in the original's pixels from its top-left corner.
/// The persisted coordinates use the encoded raster, including for EXIF-oriented pictures.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PageCorners {
    pub points: [Point; 4],
}

// Corners are compared only after `validate`, which refuses values that are not finite.
impl Eq for PageCorners {}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn length(a: Point) -> f64 {
    a[0].hypot(a[1])
}

/// Twice the signed area; positive for top left, top right, bottom right, bottom left.
fn shoelace(points: &[Point]) -> f64 {
    (0..points.len())
        .map(|i| cross(points[i], points[(i + 1) % points.len()]))
        .sum()
}

impl PageCorners {
    /// The corners must lie inside the photo and make a convex four-sided page, in reading
    /// order, covering at least one percent of the photo.
    pub fn validate(&self, width: u32, height: u32) -> Result<()> {
        let (w, h) = (f64::from(width), f64::from(height));
        for [x, y] in self.points {
            ensure!(
                x.is_finite() && y.is_finite(),
                "A page corner is not a number"
            );
            ensure!(
                (-0.5..=w + 0.5).contains(&x) && (-0.5..=h + 0.5).contains(&y),
                "Each page corner must be inside the photo"
            );
        }
        let p = self.points;
        for i in 0..4 {
            let turn = cross(
                sub(p[(i + 1) % 4], p[i]),
                sub(p[(i + 2) % 4], p[(i + 1) % 4]),
            );
            ensure!(
                turn > 0.0,
                "The corners must go top left, top right, bottom right, bottom left around a page"
            );
        }
        ensure!(
            shoelace(&p) / 2.0 >= 0.01 * w * h,
            "The marked page is too small to straighten"
        );
        Ok(())
    }

    fn scaled(&self, sx: f64, sy: f64) -> Self {
        Self {
            points: self.points.map(|[x, y]| [x * sx, y * sy]),
        }
    }
}

/// The page's true width over its height, measured from the perspective of its corners.
///
/// A rectangle seen by a pinhole camera fixes the camera's focal length, and with it the
/// rectangle's shape (Zhang and He, "Whiteboard scanning and image enhancement", 2007). The
/// principal point is taken to be the photo's centre. When the photo shows the page square
/// on, or tilted about one axis only, the focal length cannot be measured and a typical
/// phone camera's (0.8 of the photo's long side) is assumed.
pub fn page_ratio(corners: &PageCorners, width: u32, height: u32) -> f64 {
    let (u0, v0) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let long = f64::from(width.max(height));
    let m = corners.points.map(|[x, y]| [x - u0, y - v0, 1.0]);
    let (m1, m2, m3, m4) = (m[0], m[1], m[3], m[2]);
    let cross3 = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let k2 = dot(cross3(m1, m4), m3) / dot(cross3(m2, m4), m3);
    let k3 = dot(cross3(m1, m4), m2) / dot(cross3(m3, m4), m2);
    let n2 = [k2 * m2[0] - m1[0], k2 * m2[1] - m1[1], k2 - 1.0];
    let n3 = [k3 * m3[0] - m1[0], k3 * m3[1] - m1[1], k3 - 1.0];
    let f2 = -(n2[0] * n3[0] + n2[1] * n3[1]) / (n2[2] * n3[2]);
    let f2 = if f2.is_finite() && (0.3 * long).powi(2) <= f2 && f2 <= (4.0 * long).powi(2) {
        f2
    } else {
        (0.8 * long).powi(2)
    };
    let span = |n: [f64; 3]| (n[0] * n[0] + n[1] * n[1] + f2 * n[2] * n[2]).sqrt();
    let ratio = span(n2) / span(n3);
    if ratio.is_finite() && ratio > 0.0 {
        ratio
    } else {
        // Degenerate corners: fall back on the average lengths of opposite sides.
        let p = corners.points;
        (length(sub(p[1], p[0])) + length(sub(p[2], p[3])))
            / (length(sub(p[3], p[0])) + length(sub(p[2], p[1])))
    }
}

/// The straightened page's size: [`STRAIGHTENED_LONG_SIDE`] on its long side and the
/// page's measured shape, taken as a common sheet shape when it is that close to one.
pub fn page_size(corners: &PageCorners, width: u32, height: u32) -> (u32, u32) {
    let ratio = page_ratio(corners, width, height);
    let long = ratio.max(1.0 / ratio);
    let shape = SHEETS
        .iter()
        .copied()
        .find(|sheet| (long / sheet - 1.0).abs() <= SHEET_TOLERANCE)
        .unwrap_or(long);
    let side = f64::from(STRAIGHTENED_LONG_SIDE);
    let short = ((side / shape).round() as u32).max(1);
    if ratio >= 1.0 {
        (STRAIGHTENED_LONG_SIDE, short)
    } else {
        (short, STRAIGHTENED_LONG_SIDE)
    }
}

/// The projective map from the straightened page (`width` by `height`) onto the photo.
fn homography(width: u32, height: u32, corners: &PageCorners) -> Result<[f64; 9]> {
    let (w, h) = (f64::from(width), f64::from(height));
    let page = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
    let mut a = [[0.0f64; 9]; 8];
    for (i, ([u, v], [x, y])) in page.into_iter().zip(corners.points).enumerate() {
        a[2 * i] = [u, v, 1.0, 0.0, 0.0, 0.0, -u * x, -v * x, x];
        a[2 * i + 1] = [0.0, 0.0, 0.0, u, v, 1.0, -u * y, -v * y, y];
    }
    for col in 0..8 {
        let pivot = (col..8)
            .max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))
            .expect("rows remain");
        ensure!(
            a[pivot][col].abs() > 1e-9,
            "These corners do not describe a page"
        );
        a.swap(col, pivot);
        for row in 0..8 {
            if row != col {
                let factor = a[row][col] / a[col][col];
                for k in col..9 {
                    a[row][k] -= factor * a[col][k];
                }
            }
        }
    }
    let mut out = [1.0; 9];
    for i in 0..8 {
        out[i] = a[i][8] / a[i][i];
    }
    Ok(out)
}

/// Photo pixels laid on white paper, as gray or as RGB.
fn paper(picture: &DynamicImage) -> (Vec<u8>, usize, u32, u32) {
    let gray = matches!(
        picture.color(),
        ColorType::L8 | ColorType::La8 | ColorType::L16 | ColorType::La16
    );
    let (w, h) = picture.dimensions();
    let rgb = if picture.color().has_alpha() {
        let rgba = picture.to_rgba8();
        let mut rgb = RgbImage::new(w, h);
        for (out, px) in rgb.pixels_mut().zip(rgba.pixels()) {
            let alpha = u16::from(px[3]);
            for c in 0..3 {
                out[c] = ((u16::from(px[c]) * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
            }
        }
        rgb
    } else {
        picture.to_rgb8()
    };
    if gray {
        let luma = DynamicImage::ImageRgb8(rgb).to_luma8();
        (luma.into_raw(), 1, w, h)
    } else {
        (rgb.into_raw(), 3, w, h)
    }
}

/// Warp the page inside `picture` to a `width` by `height` image. Pixels the corners
/// reach outside the photo are white paper.
fn render(
    picture: &DynamicImage,
    corners: &PageCorners,
    width: u32,
    height: u32,
) -> Result<DynamicImage> {
    let p = corners.points;
    // A page much larger in the photo than its straightened size is first reduced, so
    // sampling it once per output pixel does not alias fine hatching.
    let shrink = [
        length(sub(p[1], p[0])) / f64::from(width),
        length(sub(p[2], p[3])) / f64::from(width),
        length(sub(p[3], p[0])) / f64::from(height),
        length(sub(p[2], p[1])) / f64::from(height),
    ]
    .into_iter()
    .fold(0.0, f64::max)
        / 1.5;
    let (source, corners) = if shrink > 1.0 {
        let (w, h) = picture.dimensions();
        let (sw, sh) = (
            ((f64::from(w) / shrink).round() as u32).max(1),
            ((f64::from(h) / shrink).round() as u32).max(1),
        );
        let small = picture.resize_exact(sw, sh, FilterType::Triangle);
        let corners = corners.scaled(f64::from(sw) / f64::from(w), f64::from(sh) / f64::from(h));
        (small, corners)
    } else {
        (picture.clone(), *corners)
    };
    let (pixels, channels, sw, sh) = paper(&source);
    let m = homography(width, height, &corners)?;
    let (sw, sh) = (sw as usize, sh as usize);
    let sample = |x: f64, y: f64, c: usize| -> f64 {
        // Pixel centres sit at half-integers.
        let (x, y) = (x - 0.5, y - 0.5);
        if !(-0.5..=sw as f64 - 0.5).contains(&x) || !(-0.5..=sh as f64 - 0.5).contains(&y) {
            return 255.0;
        }
        let (x, y) = (x.clamp(0.0, (sw - 1) as f64), y.clamp(0.0, (sh - 1) as f64));
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1));
        let (fx, fy) = (x - x0 as f64, y - y0 as f64);
        let at = |xx: usize, yy: usize| f64::from(pixels[(yy * sw + xx) * channels + c]);
        let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
        let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
        top * (1.0 - fy) + bottom * fy
    };
    let mut out = vec![0u8; width as usize * height as usize * channels];
    for v in 0..height as usize {
        for u in 0..width as usize {
            let (pu, pv) = (u as f64 + 0.5, v as f64 + 0.5);
            let z = m[6] * pu + m[7] * pv + m[8];
            let x = (m[0] * pu + m[1] * pv + m[2]) / z;
            let y = (m[3] * pu + m[4] * pv + m[5]) / z;
            for c in 0..channels {
                out[(v * width as usize + u) * channels + c] = sample(x, y, c).round() as u8;
            }
        }
    }
    Ok(if channels == 1 {
        DynamicImage::ImageLuma8(GrayImage::from_raw(width, height, out).context("gray page")?)
    } else {
        DynamicImage::ImageRgb8(RgbImage::from_raw(width, height, out).context("colour page")?)
    })
}

/// Straighten the page inside a decoded photo to its scale-matched size.
pub fn straighten(picture: &DynamicImage, corners: &PageCorners) -> Result<DynamicImage> {
    let (w, h) = picture.dimensions();
    corners.validate(w, h)?;
    let (width, height) = page_size(corners, w, h);
    render(picture, corners, width, height)
}

/// Why no page was found, in words the learner can act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decline {
    /// The page and the surface behind it are too close in tone.
    LowContrast,
    /// No light region large enough to be the page.
    TooSmall,
    /// The light region reaches the photo's edge, so a corner may be cut off.
    OffEdge,
    /// The light region is not a clean four-sided shape.
    NotFourSided,
}

impl Decline {
    pub fn reason(self) -> &'static str {
        match self {
            Decline::LowContrast => {
                "The page and the surface around it are too close in tone to find its edges."
            }
            Decline::TooSmall => "No light page fills enough of the photo to find its edges.",
            Decline::OffEdge => {
                "The light area reaches the photo border. Include a margin around the page on a darker surface, or mark its corners."
            }
            Decline::NotFourSided => {
                "The page's outline is not a clean four-sided shape. A hand, a fold or a shadow may cross it."
            }
        }
    }
}

/// What [`detect`] found: the page's corners, or why it declined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detection {
    Found(PageCorners),
    Declined(Decline),
}

/// A photo offered for import: its size and the page detection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PagePhoto {
    pub width: u32,
    pub height: u32,
    pub detection: Detection,
    pub orientation: image::metadata::Orientation,
}

/// Decode a photo and look for the page in it. Nothing is written.
pub fn examine(path: &Path) -> Result<PagePhoto> {
    Ok(examine_for_capture(path)?.0)
}

/// Decode the source once for detection. A rotated/mirrored camera image also gets a
/// bounded, upright preview for the corner picker, which retains full-size coordinates.
pub fn examine_for_capture(path: &Path) -> Result<(PagePhoto, Option<Vec<u8>>)> {
    let orientation = crate::orientation::read(path)?;
    let mut picture = decode(path)?;
    picture.apply_orientation(orientation);
    let (width, height) = picture.dimensions();
    let detection = detect(&picture);
    let preview = if orientation == image::metadata::Orientation::NoTransforms {
        None
    } else {
        let mut bytes = std::io::Cursor::new(Vec::new());
        picture
            .thumbnail(width.min(1000), height.min(1000))
            .write_to(&mut bytes, image::ImageFormat::Png)?;
        Some(bytes.into_inner())
    };
    Ok((
        PagePhoto {
            width,
            height,
            detection,
            orientation,
        },
        preview,
    ))
}

/// Find a light page on a darker, plain surface.
///
/// The photo is reduced, split into light and dark by Otsu's threshold, and the largest
/// light region is taken as the page. Its outline's largest inscribed quadrilateral gives
/// the corners, refined by fitting a line to each edge. Detection declines rather than
/// guess when the page and surface are close in tone, when the light region is small or
/// reaches the photo's edge, or when its outline is not four-sided: a page on a light
/// table, a page that fills the frame, a busy or patterned surface, a curled page or a
/// hand across an edge. A dark page on a light surface is not looked for.
pub fn detect(picture: &DynamicImage) -> Detection {
    let (w0, h0) = picture.dimensions();
    if w0 < 8 || h0 < 8 {
        return Detection::Declined(Decline::TooSmall);
    }
    let small = if w0.max(h0) > DETECT_SIDE {
        picture.resize(DETECT_SIDE, DETECT_SIDE, FilterType::Triangle)
    } else {
        picture.clone()
    };
    let gray = small.to_luma8();
    let (w, h) = gray.dimensions();
    let (w_us, h_us) = (w as usize, h as usize);
    let pixels = gray.as_raw();
    // Otsu's threshold, and the separation of the two tones it finds.
    let mut hist = [0u64; 256];
    for &p in pixels {
        hist[p as usize] += 1;
    }
    let total = pixels.len() as f64;
    let sum: f64 = hist
        .iter()
        .enumerate()
        .map(|(i, &n)| i as f64 * n as f64)
        .sum();
    let (mut best, mut threshold, mut gap) = (0.0, 0usize, 0.0);
    let (mut count0, mut sum0) = (0.0, 0.0);
    for (t, &n) in hist.iter().enumerate() {
        count0 += n as f64;
        sum0 += t as f64 * n as f64;
        let count1 = total - count0;
        if count0 == 0.0 || count1 == 0.0 {
            continue;
        }
        let (mean0, mean1) = (sum0 / count0, (sum - sum0) / count1);
        let between = count0 * count1 * (mean0 - mean1).powi(2);
        if between > best {
            (best, threshold, gap) = (between, t, mean1 - mean0);
        }
    }
    if gap < 48.0 {
        return Detection::Declined(Decline::LowContrast);
    }
    // The surface is the dark area reached from the photo's edge. Everything else is
    // candidate page, so the drawing's own lines, even a frame drawn near the sheet's
    // edge, never split the page.
    let mut light: Vec<bool> = vec![true; pixels.len()];
    let mut stack: Vec<usize> = (0..pixels.len())
        .filter(|&i| {
            let (x, y) = (i % w_us, i / w_us);
            (x == 0 || y == 0 || x == w_us - 1 || y == h_us - 1) && pixels[i] as usize <= threshold
        })
        .collect();
    for &i in &stack {
        light[i] = false;
    }
    while let Some(i) = stack.pop() {
        let (x, y) = (i % w_us, i / w_us);
        let mut visit = |j: usize| {
            if light[j] && pixels[j] as usize <= threshold {
                light[j] = false;
                stack.push(j);
            }
        };
        if x > 0 {
            visit(i - 1);
        }
        if x + 1 < w_us {
            visit(i + 1);
        }
        if y > 0 {
            visit(i - w_us);
        }
        if y + 1 < h_us {
            visit(i + w_us);
        }
    }
    // The largest candidate region, four-connected.
    let mut label = vec![0u32; light.len()];
    let (mut biggest, mut biggest_size, mut biggest_edge) = (0u32, 0usize, false);
    let mut next = 0u32;
    for start in 0..light.len() {
        if !light[start] || label[start] != 0 {
            continue;
        }
        next += 1;
        label[start] = next;
        stack.push(start);
        let (mut size, mut edge) = (0usize, false);
        while let Some(i) = stack.pop() {
            size += 1;
            let (x, y) = (i % w_us, i / w_us);
            edge |= x == 0 || y == 0 || x == w_us - 1 || y == h_us - 1;
            let mut visit = |j: usize| {
                if light[j] && label[j] == 0 {
                    label[j] = next;
                    stack.push(j);
                }
            };
            if x > 0 {
                visit(i - 1);
            }
            if x + 1 < w_us {
                visit(i + 1);
            }
            if y > 0 {
                visit(i - w_us);
            }
            if y + 1 < h_us {
                visit(i + w_us);
            }
        }
        if size > biggest_size {
            (biggest, biggest_size, biggest_edge) = (next, size, edge);
        }
    }
    if (biggest_size as f64) < 0.10 * total {
        return Detection::Declined(Decline::TooSmall);
    }
    if biggest_edge {
        return Detection::Declined(Decline::OffEdge);
    }
    // The region's outline: the extreme pixel edges of each row and column.
    let mut outline = Vec::new();
    for y in 0..h_us {
        let row = &label[y * w_us..(y + 1) * w_us];
        if let (Some(a), Some(b)) = (
            row.iter().position(|&l| l == biggest),
            row.iter().rposition(|&l| l == biggest),
        ) {
            outline.push([a as f64, y as f64 + 0.5]);
            outline.push([b as f64 + 1.0, y as f64 + 0.5]);
        }
    }
    for x in 0..w_us {
        let column = (0..h_us).filter(|&y| label[y * w_us + x] == biggest);
        let mut column = column.peekable();
        if let Some(&a) = column.peek() {
            let b = column.last().unwrap_or(a);
            outline.push([x as f64 + 0.5, a as f64]);
            outline.push([x as f64 + 0.5, b as f64 + 1.0]);
        }
    }
    let hull = convex_hull(outline.clone());
    let Some(quad) = largest_quad(&hull) else {
        return Detection::Declined(Decline::NotFourSided);
    };
    if shoelace(&quad).abs() < 0.92 * shoelace(&hull).abs() {
        return Detection::Declined(Decline::NotFourSided);
    }
    let refined = refine(quad, &outline);
    let (sx, sy) = (f64::from(w0) / f64::from(w), f64::from(h0) / f64::from(h));
    let corners = PageCorners {
        points: reading_order(refined).map(|[x, y]| {
            [
                (x * sx).clamp(0.0, f64::from(w0)),
                (y * sy).clamp(0.0, f64::from(h0)),
            ]
        }),
    };
    match corners.validate(w0, h0) {
        Ok(()) => Detection::Found(corners),
        Err(_) => Detection::Declined(Decline::NotFourSided),
    }
}

/// Andrew's monotone chain.
fn convex_hull(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let mut hull: Vec<Point> = Vec::with_capacity(points.len() * 2);
    for pass in 0..2 {
        let start = hull.len();
        let iter: Box<dyn Iterator<Item = &Point>> = if pass == 0 {
            Box::new(points.iter())
        } else {
            Box::new(points.iter().rev())
        };
        for &p in iter {
            while hull.len() >= start + 2
                && cross(
                    sub(hull[hull.len() - 1], hull[hull.len() - 2]),
                    sub(p, hull[hull.len() - 1]),
                ) <= 0.0
            {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}

/// The largest quadrilateral with its corners on the hull's vertices.
fn largest_quad(hull: &[Point]) -> Option<[Point; 4]> {
    // A digitised outline has few hull vertices; thin out an unusual one.
    let step = hull.len().div_ceil(160).max(1);
    let h: Vec<Point> = hull.iter().copied().step_by(step).collect();
    let n = h.len();
    if n < 4 {
        return None;
    }
    let tri = |a: Point, b: Point, c: Point| cross(sub(b, a), sub(c, a)).abs();
    let mut best: Option<(f64, [usize; 4])> = None;
    for i in 0..n {
        for j in i + 2..n {
            let (k, left) = (i + 1..j)
                .map(|k| (k, tri(h[i], h[k], h[j])))
                .max_by(|a, b| a.1.total_cmp(&b.1))?;
            let Some((l, right)) = (j + 1..n + i)
                .map(|l| (l % n, tri(h[i], h[j], h[l % n])))
                .filter(|&(l, _)| l != i)
                .max_by(|a, b| a.1.total_cmp(&b.1))
            else {
                continue;
            };
            if best.is_none_or(|(area, _)| left + right > area) {
                best = Some((left + right, [i, k, j, l]));
            }
        }
    }
    best.map(|(_, idx)| idx.map(|i| h[i]))
}

/// Fit a line to the outline points along each side of the quadrilateral and intersect
/// neighbouring lines, which places the corners more precisely than the pixel grid.
fn refine(quad: [Point; 4], outline: &[Point]) -> [Point; 4] {
    let lines: Vec<(Point, Point)> = (0..4)
        .map(|i| {
            let (a, b) = (quad[i], quad[(i + 1) % 4]);
            let len = length(sub(b, a));
            let dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
            let normal = [-dir[1], dir[0]];
            let near: Vec<Point> = outline
                .iter()
                .copied()
                .filter(|&p| {
                    let d = sub(p, a);
                    let t = d[0] * dir[0] + d[1] * dir[1];
                    (d[0] * normal[0] + d[1] * normal[1]).abs() <= 1.5
                        && (0.1 * len..=0.9 * len).contains(&t)
                })
                .collect();
            if near.len() < 8 {
                return (a, dir);
            }
            let n = near.len() as f64;
            let mean = near
                .iter()
                .fold([0.0, 0.0], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
            let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
            for p in &near {
                let d = sub(*p, mean);
                sxx += d[0] * d[0];
                sxy += d[0] * d[1];
                syy += d[1] * d[1];
            }
            let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
            (mean, [angle.cos(), angle.sin()])
        })
        .collect();
    let mut out = quad;
    for i in 0..4 {
        let (p, r) = lines[(i + 3) % 4];
        let (q, s) = lines[i];
        let denom = cross(r, s);
        if denom.abs() < 1e-9 {
            continue;
        }
        let t = cross(sub(q, p), s) / denom;
        let corner = [p[0] + t * r[0], p[1] + t * r[1]];
        if length(sub(corner, quad[i])) <= 3.0 {
            out[i] = corner;
        }
    }
    out
}

/// Top left first, then clockwise as the page is read.
fn reading_order(mut quad: [Point; 4]) -> [Point; 4] {
    if shoelace(&quad) < 0.0 {
        quad.reverse();
    }
    let first = (0..4)
        .min_by(|&a, &b| (quad[a][0] + quad[a][1]).total_cmp(&(quad[b][0] + quad[b][1])))
        .unwrap_or(0);
    quad.rotate_left(first);
    quad
}

/// What the graph keeps on a Media node for a straightened photo. Corners are kept in
/// whole thousandths of a pixel, so the record read back is exactly what was rendered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Straightened {
    pub path: String,
    pub corners: [[i64; 2]; 4],
    pub width: u32,
    pub height: u32,
}

impl Straightened {
    pub fn corners(&self) -> PageCorners {
        PageCorners {
            points: self.corners.map(|p| p.map(|v| v as f64 / 1000.0)),
        }
    }
}

fn dir(root: &Path) -> Result<PathBuf> {
    let dir = root.join("media").join("straightened");
    fs::create_dir_all(&dir)?;
    ensure!(
        dir.symlink_metadata()?.is_dir(),
        "The straightened photo directory must be a directory inside the library"
    );
    Ok(dir)
}

/// `<digest>-<key>.jpg`, where the key names the corners and size it was made from.
fn derived_name(name: &str) -> bool {
    name.strip_suffix(".jpg")
        .and_then(|stem| stem.split_once('-'))
        .is_some_and(|(digest, key)| {
            let hex = |s: &str, n| {
                s.len() == n
                    && s.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            };
            hex(digest, 64) && hex(key, 16)
        })
}

fn usable(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
}

fn decode(path: &Path) -> Result<DynamicImage> {
    ImageReader::open(path)?
        .with_guessed_format()?
        .decode()
        .context("Decode the photo to straighten it")
}

fn publish(root: &Path, record: &Straightened, picture: &DynamicImage) -> Result<PathBuf> {
    let dir = dir(root)?;
    let name = record
        .path
        .strip_prefix("media/straightened/")
        .filter(|name| derived_name(name))
        .context("Invalid straightened photo path")?;
    let target = dir.join(name);
    if usable(&target) {
        return Ok(target);
    }
    let page = render(picture, &record.corners(), record.width, record.height)?;
    let mut temp = tempfile::Builder::new()
        .prefix(".straight-")
        .tempfile_in(&dir)?;
    {
        let mut out = BufWriter::new(temp.as_file_mut());
        page.write_with_encoder(JpegEncoder::new_with_quality(&mut out, QUALITY))?;
        out.flush()?;
    }
    temp.as_file_mut().sync_all()?;
    match temp.persist_noclobber(&target) {
        Ok(_) => {}
        // Another request published the same derived bytes first.
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.error.into()),
    }
    fs::File::open(&dir)?.sync_all()?;
    Ok(target)
}

/// Make the straightened derivative of an imported original for these corners.
pub(crate) fn write(
    root: &Path,
    media: &MediaRef,
    corners: &PageCorners,
) -> Result<(Straightened, PathBuf)> {
    let original = media_path(root, media)?;
    let picture = decode(&original)?;
    let (w, h) = picture.dimensions();
    let record = framing_record(media, corners, w, h)?;
    let path = publish(root, &record, &picture)?;
    Ok((record, path))
}

pub(crate) fn framing_record(
    media: &MediaRef,
    corners: &PageCorners,
    w: u32,
    h: u32,
) -> Result<Straightened> {
    corners.validate(w, h)?;
    let thousandths = corners
        .points
        .map(|p| p.map(|v| (v * 1000.0).round() as i64));
    let corners = &Straightened {
        path: String::new(),
        corners: thousandths,
        width: 0,
        height: 0,
    }
    .corners();
    corners.validate(w, h)?;
    let (width, height) = page_size(corners, w, h);
    let key = Sha256::digest(serde_json::to_vec(&(thousandths, width, height))?);
    let record = Straightened {
        path: format!(
            "media/straightened/{}-{}.jpg",
            media.digest,
            &format!("{key:x}")[..16]
        ),
        corners: thousandths,
        width,
        height,
    };
    Ok(record)
}

/// Return the derivative a Media node records, rebuilding it from the original when it is
/// missing, for example after a restore.
pub(crate) fn ensure_for(root: &Path, media: &MediaRef, record: &Straightened) -> Result<PathBuf> {
    let original = media_path(root, media)?;
    ensure!(
        record
            .path
            .starts_with(&format!("media/straightened/{}-", media.digest)),
        "The straightened photo does not belong to this original"
    );
    ensure!(
        record
            .path
            .strip_prefix("media/straightened/")
            .is_some_and(derived_name),
        "Invalid straightened photo path"
    );
    let root = &root.canonicalize()?;
    let target = root.join(&record.path);
    if usable(&target) {
        return Ok(target);
    }
    publish(root, record, &decode(&original)?)
}

/// Remove one derivative that the graph no longer records.
pub(crate) fn remove(root: &Path, relative: &str) -> Result<()> {
    let name = relative
        .strip_prefix("media/straightened/")
        .filter(|name| derived_name(name))
        .context("Invalid straightened photo path")?;
    match fs::remove_file(root.join("media/straightened").join(name)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => Ok(other?),
    }
}

/// Remove interrupted writes and derivatives that the graph does not record, such as one
/// left when a crash came between the file and the graph update.
pub(crate) fn reconcile(root: &Path, referenced: &HashSet<String>) -> Result<()> {
    let dir = root.join("media").join("straightened");
    let Ok(meta) = dir.symlink_metadata() else {
        return Ok(());
    };
    if !meta.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let stale = if let Some(suffix) = name.strip_prefix(".straight-") {
            suffix.len() == 6 && suffix.bytes().all(|b| b.is_ascii_alphanumeric())
        } else {
            derived_name(name) && !referenced.contains(&format!("media/straightened/{name}"))
        };
        if stale {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[cfg(test)]
#[path = "../tests/support/synthetic_photo.rs"]
pub(crate) mod synthetic_photo;

#[cfg(test)]
mod tests {
    use super::synthetic_photo::*;
    use super::*;
    use image::{GrayImage, ImageFormat, Luma, Rgb};

    fn corners_of(camera: &Camera, page: &Page) -> PageCorners {
        PageCorners {
            points: camera.corners(page),
        }
    }

    #[test]
    fn two_angles_of_one_page_overlay_within_a_pixel_from_their_corners() -> Result<()> {
        let page = a4();
        let views = two_views();
        let mut pages = vec![];
        for camera in &views {
            let photo = DynamicImage::ImageRgb8(camera.photograph(&page));
            let corners = corners_of(camera, &page);
            let ratio = page_ratio(&corners, camera.width, camera.height);
            assert!((ratio / (page.w / page.h) - 1.0).abs() < 0.01, "{ratio}");
            pages.push(straighten(&photo, &corners)?);
        }
        // Scale-matched: the same sheet gives the same size from either distance.
        assert_eq!(pages[0].dimensions(), (1131, STRAIGHTENED_LONG_SIDE));
        let worst = misregistration(&page, &pages[0], &pages[1]);
        eprintln!(
            "known corners: dots of the two straightened pages differ by at most {worst:.2} px"
        );
        assert!(worst < 1.5, "dots differ by {worst:.2} px");
        Ok(())
    }

    #[test]
    fn detected_corners_straighten_two_angles_to_overlay_within_a_few_pixels() -> Result<()> {
        let page = a4();
        let mut pages = vec![];
        for camera in &two_views() {
            let photo = DynamicImage::ImageRgb8(camera.photograph(&page));
            let Detection::Found(found) = detect(&photo) else {
                panic!("the page on a dark table was not found");
            };
            let truth = corners_of(camera, &page);
            for (f, t) in found.points.iter().zip(truth.points) {
                assert!(length(sub(*f, t)) < 1.0, "corner {f:?} vs {t:?}");
            }
            pages.push(straighten(&photo, &found)?);
        }
        let worst = misregistration(&page, &pages[0], &pages[1]);
        eprintln!(
            "detected corners: dots of the two straightened pages differ by at most {worst:.2} px"
        );
        assert!(worst < 3.0, "dots differ by {worst:.2} px");
        // With DLE_STRAIGHTEN_EVIDENCE set to a directory, keep the pictures for a person.
        if let Some(dir) = std::env::var_os("DLE_STRAIGHTEN_EVIDENCE") {
            let dir = Path::new(&dir);
            fs::create_dir_all(dir)?;
            for (n, camera) in two_views().iter().enumerate() {
                camera
                    .photograph(&page)
                    .save(dir.join(format!("photo-{}.png", n + 1)))?;
                pages[n].save(dir.join(format!("straightened-{}.png", n + 1)))?;
            }
            // Red where only the first page is dark, cyan where only the second is.
            let (a, b) = (pages[0].to_luma8(), pages[1].to_luma8());
            RgbImage::from_fn(a.width(), a.height(), |x, y| {
                let (pa, pb) = (a.get_pixel(x, y)[0], b.get_pixel(x, y)[0]);
                Rgb([pb, pa, pa])
            })
            .save(dir.join("overlay.png"))?;
        }
        Ok(())
    }

    #[test]
    fn an_unusual_sheet_keeps_its_measured_shape() {
        let page = Page { w: 300.0, h: 354.0 };
        for camera in &two_views() {
            let corners = corners_of(camera, &page);
            let ratio = page_ratio(&corners, camera.width, camera.height);
            assert!((ratio / (300.0 / 354.0) - 1.0).abs() < 0.01, "{ratio}");
            let (w, h) = page_size(&corners, camera.width, camera.height);
            assert_eq!(h, STRAIGHTENED_LONG_SIDE);
            assert!((i64::from(w) - 1356).abs() <= 8, "{w}");
        }
    }

    #[test]
    fn a_square_on_or_one_axis_photo_still_gets_a_plausible_shape() {
        let page = a4();
        for tilt in [[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, 0.0, 30.0]] {
            let camera = Camera {
                width: 1600,
                height: 1200,
                focal: 1280.0,
                tilt,
                distance: 520.0,
                shift: [0.0, 0.0],
            };
            let corners = corners_of(&camera, &page);
            assert_eq!(
                page_size(&corners, 1600, 1200),
                (1131, STRAIGHTENED_LONG_SIDE),
                "{tilt:?}"
            );
        }
    }

    #[test]
    fn detection_declines_when_it_cannot_see_a_clean_page() {
        let page = a4();
        let camera = &two_views()[0];
        // A white page on a white table.
        let pale = RgbImage::from_fn(800, 600, |x, y| {
            let inside = (200..600).contains(&x) && (100..500).contains(&y);
            Rgb(if inside { [240; 3] } else { [228; 3] })
        });
        assert_eq!(
            detect(&DynamicImage::ImageRgb8(pale)),
            Detection::Declined(Decline::LowContrast)
        );
        // Dark graphite gives the whole picture ample contrast, but the light
        // table and sheet still join. Seeing a light border cannot tell us that
        // the physical page actually ran outside the frame.
        let drawn_on_pale = GrayImage::from_fn(800, 600, |x, y| {
            let inside = (200..600).contains(&x) && (100..500).contains(&y);
            let stroke = inside && (230..550).contains(&x) && (y % 28 < 4);
            Luma([if stroke {
                32
            } else if inside {
                240
            } else {
                228
            }])
        });
        assert_eq!(
            detect(&DynamicImage::ImageLuma8(drawn_on_pale)),
            Detection::Declined(Decline::OffEdge)
        );
        assert!(Decline::OffEdge.reason().contains("light area"));
        // A page that runs off the frame.
        let close = Camera {
            distance: 260.0,
            ..two_views()[0]
        };
        assert_eq!(
            detect(&DynamicImage::ImageRgb8(close.photograph(&page))),
            Detection::Declined(Decline::OffEdge)
        );
        // A page far away.
        let far = Camera {
            distance: 2600.0,
            ..two_views()[0]
        };
        assert_eq!(
            detect(&DynamicImage::ImageRgb8(far.photograph(&page))),
            Detection::Declined(Decline::TooSmall)
        );
        // A round white plate is light and inside the frame but not four-sided.
        let plate = GrayImage::from_fn(800, 600, |x, y| {
            let d = (f64::from(x) - 400.0).hypot(f64::from(y) - 300.0);
            Luma([if d < 220.0 { 235 } else { 60 }])
        });
        assert_eq!(
            detect(&DynamicImage::ImageLuma8(plate)),
            Detection::Declined(Decline::NotFourSided)
        );
        // A dark hand across a corner of the page.
        let mut covered = camera.photograph(&page);
        let corner = corners_of(camera, &page).points[2];
        for (x, y, px) in covered.enumerate_pixels_mut() {
            if (f64::from(x) - corner[0]).hypot(f64::from(y) - corner[1]) < 170.0 {
                *px = Rgb([70, 50, 40]);
            }
        }
        assert_eq!(
            detect(&DynamicImage::ImageRgb8(covered)),
            Detection::Declined(Decline::NotFourSided)
        );
        // Every reason is a plain sentence.
        for decline in [
            Decline::LowContrast,
            Decline::TooSmall,
            Decline::OffEdge,
            Decline::NotFourSided,
        ] {
            assert!(decline.reason().ends_with('.'));
        }
    }

    #[test]
    fn corners_out_of_order_or_outside_the_photo_are_refused() {
        let ok = PageCorners {
            points: [[10.0, 10.0], [90.0, 12.0], [88.0, 80.0], [12.0, 78.0]],
        };
        assert!(ok.validate(100, 100).is_ok());
        let mut swapped = ok;
        swapped.points.swap(1, 3);
        assert!(swapped.validate(100, 100).is_err());
        let mut bowtie = ok;
        bowtie.points.swap(2, 3);
        assert!(bowtie.validate(100, 100).is_err());
        let mut outside = ok;
        outside.points[2] = [120.0, 80.0];
        assert!(outside.validate(100, 100).is_err());
        let mut nan = ok;
        nan.points[0][0] = f64::NAN;
        assert!(nan.validate(100, 100).is_err());
        let tiny = PageCorners {
            points: [[10.0, 10.0], [14.0, 10.0], [14.0, 14.0], [10.0, 14.0]],
        };
        assert!(tiny.validate(100, 100).is_err());
    }

    #[test]
    fn the_original_stays_untouched_and_derivatives_are_kept_by_corners() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let page = a4();
        let camera = &two_views()[0];
        let source = root.join("phone.jpg");
        camera
            .photograph(&page)
            .save_with_format(&source, ImageFormat::Jpeg)?;
        let media = crate::media::stage(root, &source)?;
        let original = root.join(&media.relative_path);
        let bytes = fs::read(&original)?;
        let corners = corners_of(camera, &page);
        let (record, path) = write(root, &media, &corners)?;
        assert_eq!(fs::read(&original)?, bytes);
        assert_eq!(
            format!("{:x}", Sha256::digest(fs::read(&original)?)),
            media.digest
        );
        assert_eq!(path, root.join(&record.path));
        assert!(
            record
                .path
                .starts_with(&format!("media/straightened/{}-", media.digest))
        );
        assert_eq!(
            (record.width, record.height),
            (1131, STRAIGHTENED_LONG_SIDE)
        );
        let made = fs::read(&path)?;
        assert_eq!(image::load_from_memory(&made)?.dimensions(), (1131, 1600));
        // The same corners name the same file; a deleted one is rebuilt identically.
        assert_eq!(write(root, &media, &corners)?.0, record);
        fs::remove_file(&path)?;
        assert_eq!(ensure_for(root, &media, &record)?, path.canonicalize()?);
        assert_eq!(fs::read(&path)?, made);
        // Other corners name another file.
        let mut nudged = corners;
        nudged.points[0][0] += 3.0;
        let (other, _) = write(root, &media, &nudged)?;
        assert_ne!(other.path, record.path);
        // Unrecorded derivatives and interrupted writes are removed; others stay.
        let dir = root.join("media/straightened");
        fs::write(dir.join(".straight-Ab12Cd"), b"partial")?;
        fs::write(dir.join("notes.txt"), b"kept")?;
        reconcile(root, &HashSet::from([record.path.clone()]))?;
        let mut names: Vec<_> = fs::read_dir(&dir)?
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        let mut expected = vec![
            record
                .path
                .trim_start_matches("media/straightened/")
                .to_owned(),
            "notes.txt".to_owned(),
        ];
        expected.sort();
        assert_eq!(names, expected);
        assert_eq!(fs::read(&original)?, bytes);
        // A record pointing at another original is refused.
        let mut stray = record.clone();
        stray.path = format!(
            "media/straightened/{}-{}.jpg",
            "c".repeat(64),
            "d".repeat(16)
        );
        assert!(ensure_for(root, &media, &stray).is_err());
        Ok(())
    }
}
