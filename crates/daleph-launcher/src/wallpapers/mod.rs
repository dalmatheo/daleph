mod awww;
mod extension;
mod monitors;
mod scan;
#[cfg(test)]
mod tests;

pub use awww::{
    execute_wallpaper_action, pick_random_per_monitor, set_random_per_monitor,
    set_random_wallpaper, set_wallpaper,
};
pub use extension::WallpaperExtension;
pub use monitors::detect_monitors;
pub use scan::{
    decode_wallpaper_thumbnail, is_supported_wallpaper, resolve_wallpaper_dir, scan_wallpapers,
    WallpaperItem,
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum WallpaperTarget {
    #[default]
    AllMonitors,
    Monitor(String),
}
