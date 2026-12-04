use super::messages::Message;
use super::state::GreeterApp;
use super::styles::{fade, font_medium, font_semibold, mix};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, image, stack, text, Space};
use iced::{Color, ContentFit, Element, Length};

impl GreeterApp {
    pub fn view(&self, window: iced::window::Id) -> Element<'_, Message> {
        let primary = self.is_primary_window(window);
        let backdrop = self.backdrop_layer();
        let scrim = self.scrim_layer();
        let foreground = if primary {
            self.primary_foreground()
        } else {
            self.secondary_foreground()
        };
        stack![backdrop, scrim, foreground]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn is_primary_window(&self, window: iced::window::Id) -> bool {
        match self.primary_window.get() {
            Some(id) => id == window,
            None => {
                self.primary_window.set(Some(window));
                true
            }
        }
    }

    fn backdrop_layer(&self) -> Element<'_, Message> {
        let p = self.palette;
        if let Some(handle) = self
            .bg_plan
            .current_path()
            .and_then(|path| self.bg_cache.get(path))
        {
            return image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                .into();
        }
        let grad = mix(p.backdrop, p.accent, 0.08);
        container(Space::new(Length::Fill, Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(grad.into()),
                ..container::Style::default()
            })
            .into()
    }

    fn scrim_layer(&self) -> Element<'_, Message> {
        let dim = self.config.background_dim.clamp(0.0, 0.85);
        let tint = fade(Color::BLACK, dim);
        container(Space::new(Length::Fill, Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(tint.into()),
                ..container::Style::default()
            })
            .into()
    }

    fn primary_foreground(&self) -> Element<'_, Message> {
        let card_wrap = container(self.login_card_view())
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center);

        column![self.topbar_view(), card_wrap]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn secondary_foreground(&self) -> Element<'_, Message> {
        let p = self.palette;
        container(
            column![
                text(self.clock.time.as_str())
                    .size(p.px(56.0))
                    .font(font_semibold())
                    .color(fade(p.fg, 0.86)),
                text(self.clock.date.as_str())
                    .size(p.px(15.0))
                    .font(font_medium())
                    .color(fade(p.secondary, 0.82)),
            ]
            .spacing(p.px(6.0))
            .align_x(Horizontal::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
    }
}
