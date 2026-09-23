mod lookup;
mod pixmap;
#[cfg(test)]
mod tests;

pub use lookup::resolve_icon_name;

use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Icon {
    #[default]
    None,
    File(PathBuf),
    Rgba {
        width: u32,
        height: u32,
        pixels: Arc<[u8]>,
    },
}

const MAX_PIXMAP: u32 = 48;
pub(super) const TARGET_SIZE: u16 = 32;

pub(crate) fn build(
    name: Option<&str>,
    pixmaps: &[(i32, i32, &[u8])],
    theme_path: Option<&str>,
) -> Icon {
    if let Some(file) = name.and_then(|name| lookup::resolve_name(name, theme_path)) {
        return Icon::File(file);
    }

    let widths: Vec<i32> = pixmaps.iter().map(|p| p.0).collect();
    if let Some(index) = pixmap::pick_pixmap(&widths) {
        let (width, height, argb) = pixmaps[index];
        if let Some(rgba) = pixmap::argb_to_rgba(width as u32, height as u32, argb) {
            let (w, h, pixels) = pixmap::downscale(width as u32, height as u32, rgba, MAX_PIXMAP);
            return Icon::Rgba {
                width: w,
                height: h,
                pixels: pixels.into(),
            };
        }
    }

    Icon::None
}
