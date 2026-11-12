mod cache;
mod desktop;
mod history;
mod icons;
mod launch;
#[cfg(test)]
mod tests;

pub use cache::{load_cached_desktop_apps, scan_desktop_apps};
pub use desktop::DesktopApp;
pub use history::{load_history, record_launch};
pub use icons::resolve_icon_name;
pub use launch::launch_desktop;
