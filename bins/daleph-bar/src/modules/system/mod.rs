mod audio;
mod audio_items;
mod bar_pill;
mod bluetooth;
mod buttons;
mod dashboard;
mod header;
mod icons;
mod media;
mod messages;
mod notif_card;
mod notifications;
mod palette;
mod power;
mod slider;
mod state;
mod tile;
mod toast;
mod widgets;

#[cfg(test)]
mod tests;

pub use bar_pill::SystemModule;
pub use messages::{SystemFeedback, SystemMessage, SystemView};
pub use state::SystemState;
pub use toast::{toast_overlay_size, toast_overlay_view};

use super::wifi::{self, WifiState};
use crate::animation::Animator;
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use iced::widget::{column, container, Space};
use iced::{Element, Length};
use palette::Palette;

pub const POPUP_WIDTH: u32 = 372;
pub const POPUP_HEIGHT: u32 = 448;

pub fn popup_size(theme: &ThemeConfig) -> (u32, u32) {
    (ui::su(theme, POPUP_WIDTH), ui::su(theme, POPUP_HEIGHT))
}

pub fn popup_view<'a>(
    theme: &ThemeConfig,
    anim: &Animator,
    sys: &'a SystemState,
    wifi_state: &'a WifiState,
    reveal: f32,
) -> Element<'a, Message> {
    if sys.view == SystemView::Wifi {
        return wifi::popup_view_with_back(
            theme,
            anim,
            wifi_state,
            reveal,
            Some(Message::System(SystemMessage::ShowDashboard)),
        );
    }

    let p = Palette::from_theme(theme, reveal);
    let panel_style = ui::popup_panel_style_with_alpha(theme, p.alpha);
    container(popup_content(theme, sys, wifi_state, &p))
        .padding(theme.metrics.padding * 1.25)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme| panel_style)
        .into()
}

fn popup_content<'a>(
    theme: &ThemeConfig,
    sys: &'a SystemState,
    wifi_state: &'a WifiState,
    p: &Palette,
) -> Element<'a, Message> {
    let mut content = column![header::header_bar(sys, p)].spacing(p.px(10.0));
    if let Some(banner) = header::feedback_banner(sys, p) {
        content = content.push(banner);
    }
    let body = popup_body(theme, sys, wifi_state, p);
    content = content.push(container(body).width(Length::Fill).height(Length::Fill));

    if sys.view == SystemView::Dashboard {
        content = content.push(match sys.pending_power {
            Some(action) => power::power_confirm_bar(action, p),
            None => power::power_bar(p),
        });
    }
    content.into()
}

fn popup_body<'a>(
    theme: &ThemeConfig,
    sys: &'a SystemState,
    wifi_state: &'a WifiState,
    p: &Palette,
) -> Element<'a, Message> {
    match sys.view {
        SystemView::Dashboard => dashboard::dashboard_view(sys, wifi_state, p),
        SystemView::Bluetooth => bluetooth::bluetooth_view(theme, sys, p),
        SystemView::Audio => audio::audio_view(theme, sys, p),
        SystemView::Notifications => notifications::notifications_view(theme, sys, p),
        SystemView::Wifi => Space::new(Length::Shrink, Length::Shrink).into(),
    }
}
