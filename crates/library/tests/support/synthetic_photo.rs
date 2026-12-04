//! Synthetic page photos for the straightening tests: a drawn sheet photographed by a
//! pinhole camera from any angle and distance, on a dark wooden table. Shared by the
//! library's unit tests and its embedded test, so it uses only `image` and `std`.
#![allow(dead_code)]
use image::{DynamicImage, GenericImageView, GrayImage, Rgb, RgbImage};

pub type Point = [f64; 2];

fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Page width and height in page units, and the drawing on it: a frame, crossing
/// diagonals and a grid of dots whose centres are the landmarks of the overlay test.
pub struct Page {
    pub w: f64,
    pub h: f64,
}

impl Page {
    pub fn dots(&self) -> Vec<Point> {
        let mut dots = vec![];
        for i in 1..=4 {
            for j in 1..=5 {
                dots.push([self.w * f64::from(i) / 5.0, self.h * f64::from(j) / 6.0]);
            }
        }
        dots
    }

    /// Gray value of the drawing at page point (x, y), in page units.
    fn ink(&self, x: f64, y: f64) -> f64 {
        let margin = 0.06 * self.w;
        let line = 0.004 * self.w;
        let near_frame = ((x - margin).abs() < line || (x - (self.w - margin)).abs() < line)
            && (margin..=self.h - margin).contains(&y)
            || ((y - margin).abs() < line || (y - (self.h - margin)).abs() < line)
                && (margin..=self.w - margin).contains(&x);
        if near_frame {
            return 60.0;
        }
        let radius = 0.018 * self.w;
        if self
            .dots()
            .iter()
            .any(|d| (x - d[0]).hypot(y - d[1]) < radius)
        {
            return 30.0;
        }
        // A diagonal stroke across the sheet, kept inside the frame.
        let along = (x / self.w - y / self.h).abs() * self.w.min(self.h);
        if along < line
            && (margin * 2.0..self.w - margin * 2.0).contains(&x)
            && (margin * 2.0..self.h - margin * 2.0).contains(&y)
        {
            return 90.0;
        }
        236.0
    }
}

/// A camera looking at the page lying in the plane z = 0.
pub struct Camera {
    pub width: u32,
    pub height: u32,
    pub focal: f64,
    /// Rotations about x, y and z, in degrees, and the page centre's distance.
    pub tilt: [f64; 3],
    pub distance: f64,
    /// Offset of the page's centre in the image, in page units.
    pub shift: [f64; 2],
}

impl Camera {
    fn rotation(&self) -> [[f64; 3]; 3] {
        let [a, b, c] = self.tilt.map(f64::to_radians);
        let rx = [
            [1.0, 0.0, 0.0],
            [0.0, a.cos(), -a.sin()],
            [0.0, a.sin(), a.cos()],
        ];
        let ry = [
            [b.cos(), 0.0, b.sin()],
            [0.0, 1.0, 0.0],
            [-b.sin(), 0.0, b.cos()],
        ];
        let rz = [
            [c.cos(), -c.sin(), 0.0],
            [c.sin(), c.cos(), 0.0],
            [0.0, 0.0, 1.0],
        ];
        let mul = |p: [[f64; 3]; 3], q: [[f64; 3]; 3]| {
            let mut out = [[0.0; 3]; 3];
            for i in 0..3 {
                for j in 0..3 {
                    out[i][j] = (0..3).map(|k| p[i][k] * q[k][j]).sum();
                }
            }
            out
        };
        mul(rz, mul(ry, rx))
    }

    /// The photo pixel where a page point appears.
    pub fn project(&self, page: &Page, [x, y]: Point) -> Point {
        let r = self.rotation();
        let local = [x - page.w / 2.0, y - page.h / 2.0, 0.0];
        let mut cam = [0.0; 3];
        for (i, out) in cam.iter_mut().enumerate() {
            *out = (0..3).map(|k| r[i][k] * local[k]).sum();
        }
        cam[0] += self.shift[0];
        cam[1] += self.shift[1];
        cam[2] += self.distance;
        [
            f64::from(self.width) / 2.0 + self.focal * cam[0] / cam[2],
            f64::from(self.height) / 2.0 + self.focal * cam[1] / cam[2],
        ]
    }

    /// Where the page's top left, top right, bottom right and bottom left corners appear.
    pub fn corners(&self, page: &Page) -> [Point; 4] {
        [[0.0, 0.0], [page.w, 0.0], [page.w, page.h], [0.0, page.h]].map(|p| self.project(page, p))
    }

    /// Photograph the page on a dark wooden table, supersampled four times per pixel.
    pub fn photograph(&self, page: &Page) -> RgbImage {
        // Invert the projection: a photo pixel's ray meets the page plane.
        let r = self.rotation();
        let normal = [r[0][2], r[1][2], r[2][2]];
        let ex = [r[0][0], r[1][0], r[2][0]];
        let ey = [r[0][1], r[1][1], r[2][1]];
        let origin = [self.shift[0], self.shift[1], self.distance];
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (cx, cy) = (f64::from(self.width) / 2.0, f64::from(self.height) / 2.0);
        RgbImage::from_fn(self.width, self.height, |px, py| {
            let mut total = [0.0; 3];
            for s in 0..4 {
                let u = f64::from(px) + 0.25 + 0.5 * f64::from(s % 2);
                let v = f64::from(py) + 0.25 + 0.5 * f64::from(s / 2);
                let ray = [(u - cx) / self.focal, (v - cy) / self.focal, 1.0];
                let t = dot(origin, normal) / dot(ray, normal);
                let hit = [
                    ray[0] * t - origin[0],
                    ray[1] * t - origin[1],
                    ray[2] * t - origin[2],
                ];
                let (x, y) = (dot(hit, ex) + page.w / 2.0, dot(hit, ey) + page.h / 2.0);
                let colour = if t > 0.0 && (0.0..page.w).contains(&x) && (0.0..page.h).contains(&y)
                {
                    let g = page.ink(x, y);
                    [g, g * 0.98, g * 0.94]
                } else {
                    // Wood grain: dark, gently varying.
                    let grain = ((u * 0.05 + (v * 0.013).sin() * 3.0).sin() * 8.0).round();
                    [74.0 + grain, 52.0 + grain, 38.0 + grain]
                };
                for c in 0..3 {
                    total[c] += colour[c] / 4.0;
                }
            }
            Rgb(total.map(|c| c.round().clamp(0.0, 255.0) as u8))
        })
    }
}

pub fn a4() -> Page {
    Page {
        w: 210.0,
        h: 210.0 * std::f64::consts::SQRT_2,
    }
}

/// Two cameras: one high and turned, one low, closer and tilted the other way.
pub fn two_views() -> [Camera; 2] {
    [
        Camera {
            width: 1600,
            height: 1200,
            focal: 1280.0,
            tilt: [18.0, -12.0, 9.0],
            distance: 520.0,
            shift: [-10.0, 6.0],
        },
        Camera {
            width: 1600,
            height: 1200,
            focal: 1280.0,
            tilt: [-24.0, 15.0, -6.0],
            distance: 430.0,
            shift: [14.0, -4.0],
        },
    ]
}

/// The centre of the dark dot nearest `expected` in a straightened page.
pub fn dot_centre(page: &GrayImage, expected: Point) -> Point {
    let r = 22i64;
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
    for y in (expected[1] as i64 - r)..=(expected[1] as i64 + r) {
        for x in (expected[0] as i64 - r)..=(expected[0] as i64 + r) {
            if x < 0 || y < 0 || x >= i64::from(page.width()) || y >= i64::from(page.height()) {
                continue;
            }
            let darkness = (150.0 - f64::from(page.get_pixel(x as u32, y as u32)[0])).max(0.0);
            sx += darkness * (x as f64 + 0.5);
            sy += darkness * (y as f64 + 0.5);
            n += darkness;
        }
    }
    [sx / n, sy / n]
}

/// The largest distance between matching dots of two straightened pages of `page`.
pub fn misregistration(page: &Page, a: &DynamicImage, b: &DynamicImage) -> f64 {
    assert_eq!(a.dimensions(), b.dimensions());
    let (a, b) = (a.to_luma8(), b.to_luma8());
    let scale = f64::from(a.width()) / page.w;
    page.dots()
        .into_iter()
        .map(|[x, y]| {
            let expected = [x * scale, y * scale];
            let (pa, pb) = (dot_centre(&a, expected), dot_centre(&b, expected));
            assert!(distance(pa, expected) < 4.0, "{pa:?} far from {expected:?}");
            distance(pa, pb)
        })
        .fold(0.0, f64::max)
}
