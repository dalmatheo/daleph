pub mod clock;
pub mod system;
pub mod tray;
pub mod wifi;
pub mod workspaces;

pub use clock::Clock;
pub use system::{SystemModule, SystemState};
pub use tray::{TrayModule, TrayState};
pub use wifi::WifiState;
pub use workspaces::Workspaces;

use crate::animation::Animator;
use crate::Message;
use daleph_theme::ThemeConfig;
use iced::Element;

pub struct ViewContext<'a> {
    pub theme: &'a ThemeConfig,
    pub anim: &'a Animator,
    pub tray: &'a TrayState,
    pub wifi: &'a WifiState,
    pub system: &'a SystemState,
    pub bar_idx: usize,
}

pub trait Module {
    fn update(&mut self, message: &Message) -> bool;

    fn sync_animations(&self, _anim: &mut Animator, _immediate: bool) {}

    fn view(&self, ctx: &ViewContext<'_>) -> Element<'_, Message>;
}
