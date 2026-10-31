mod buttons;
mod connect;
mod connect_advanced;
mod details;
mod header;
mod icons;
mod list;
mod messages;
mod palette;
mod saved;
mod state;
mod widgets;

#[cfg(test)]
mod tests;

pub use icons::status_svg_icon;
pub use messages::{WifiFeedback, WifiMessage};
pub use state::{ConnectForm, WifiState, WifiView};

use crate::animation::Animator;
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use iced::widget::{column, container};
use iced::{Element, Length};
use palette::Palette;

pub fn popup_view_with_back<'a>(
    theme: &ThemeConfig,
    _anim: &Animator,
    state: &'a WifiState,
    reveal: f32,
    root_back: Option<Message>,
) -> Element<'a, Message> {
    let p = Palette::from_theme(theme, reveal);
    let pad = theme.metrics.padding * 1.25;
    let mut content = column![header::header_bar(state, &p, root_back)].spacing(10);

    if let Some(banner) = header::feedback_banner(state, &p) {
        content = content.push(banner);
    }

    let body = popup_body(theme, state, &p);
    content = content.push(container(body).width(Length::Fill).height(Length::Fill));

    if matches!(state.view, WifiView::Networks) {
        content = content.push(header::footer_bar(state, &p));
    }

    let panel_style = ui::popup_panel_style_with_alpha(theme, p.alpha);
    container(content)
        .padding(pad)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme| panel_style)
        .into()
}

fn popup_body<'a>(theme: &ThemeConfig, state: &'a WifiState, p: &Palette) -> Element<'a, Message> {
    match &state.view {
        WifiView::Networks => list::networks_view(theme, state, p),
        WifiView::Connect(form) => connect::connect_form_view(theme, state, form, p),
        WifiView::Details => details::details_view(theme, state, p),
        WifiView::Saved => saved::saved_view(theme, state, p),
    }
}
