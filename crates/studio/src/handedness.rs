//! Orientation changes apply only to teaching plates that contain no lettering.
use gpui::{App, Asset, Global, ImageCacheError, ImageSource, RenderImage, Window};
use std::{path::PathBuf, sync::Arc};

pub(crate) struct DrawingHand(pub bool);
impl Global for DrawingHand {}

pub(crate) fn left(cx: &App) -> bool {
    cx.try_global::<DrawingHand>().is_some_and(|hand| hand.0)
}

struct ReflectedRaster;
impl Asset for ReflectedRaster {
    type Source = PathBuf;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;
    fn load(
        source: Self::Source,
        _: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        async move {
            let mut pixels = image::open(source)
                .map_err(|e| Arc::new(anyhow::Error::from(e)))?
                .fliph()
                .into_rgba8();
            for pixel in pixels.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Ok(Arc::new(RenderImage::new([image::Frame::new(pixels)])))
        }
    }
}
pub(crate) fn raster(path: PathBuf, reflect: bool) -> ImageSource {
    if reflect {
        ImageSource::from(move |window: &mut Window, cx: &mut App| {
            window.use_asset::<ReflectedRaster>(&path, cx)
        })
    } else {
        path.into()
    }
}

/// Captions and fallback messages keep their reading direction.
pub(crate) fn orient_html(plate: String, reflect: bool) -> String {
    if reflect && (plate.starts_with("<svg") || plate.starts_with("<img")) {
        format!("<span style=\"display:block;transform:scaleX(-1)\">{plate}</span>")
    } else {
        plate
    }
}
