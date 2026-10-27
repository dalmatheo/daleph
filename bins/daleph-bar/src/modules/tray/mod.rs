mod bar;
mod menu;
mod menu_layout;
mod state;
#[cfg(test)]
mod tests;

pub use bar::TrayModule;
pub use menu::menu_view;
pub use menu_layout::menu_popup_size;
pub use state::TrayState;
