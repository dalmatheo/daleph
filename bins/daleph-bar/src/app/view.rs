use super::bar::BarState;
use super::state::{App, Popup, PopupContent};
use super::Message;
use crate::modules::{system, tray, Module, ViewContext};
use crate::ui;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, row, Space};
use iced::{Element, Length};

impl App {
    pub fn view(&self, window: iced::window::Id) -> Element<'_, Message> {
        if let Some(transient) = self.transient_window_view(window) {
            return transient;
        }
        let Some(bar_idx) = self.resolve_bar_index(window) else {
            return Space::new(Length::Fill, Length::Fill).into();
        };
        self.bar_view(bar_idx)
    }

    fn transient_window_view(&self, window: iced::window::Id) -> Option<Element<'_, Message>> {
        if self.closing_windows.contains(&window) {
            return Some(Space::new(Length::Fill, Length::Fill).into());
        }
        if let Some(popup) = &self.popup {
            if popup.id == window {
                return Some(if popup.ready {
                    self.popup_content_view(popup)
                } else {
                    Space::new(Length::Fill, Length::Fill).into()
                });
            }
        }
        if let Some(tw) = &self.toast_window {
            if tw.id == window {
                return Some(if tw.ready {
                    system::toast_overlay_view(&self.theme, &self.system)
                } else {
                    Space::new(Length::Fill, Length::Fill).into()
                });
            }
        }
        None
    }

    fn assign_window_id(&self, target_idx: usize, window: iced::window::Id) {
        for (idx, bar) in self.bars.iter().enumerate() {
            if idx != target_idx && bar.window_id.get() == Some(window) {
                bar.window_id.set(None);
            }
        }
        if let Some(bar) = self.bars.get(target_idx) {
            bar.window_id.set(Some(window));
        }
    }

    fn resolve_bar_by_output(&self, output_name: &str, window: iced::window::Id) -> Option<usize> {
        let idx = [output_name, "default"].into_iter().find_map(|target| {
            self.bars
                .iter()
                .position(|b| b.monitor_name.as_deref() == Some(target))
        })?;
        self.assign_window_id(idx, window);
        Some(idx)
    }

    fn resolve_bar_index(&self, window: iced::window::Id) -> Option<usize> {
        if let Some(output_name) = iced_layershell::window_output_name(window) {
            return self.resolve_bar_by_output(&output_name, window);
        }
        if let Some(idx) = self
            .bars
            .iter()
            .position(|b| b.window_id.get() == Some(window))
        {
            return Some(idx);
        }
        if let Some(idx) = self.bars.iter().position(|b| b.window_id.get().is_none()) {
            self.bars[idx].window_id.set(Some(window));
            return Some(idx);
        }
        None
    }

    fn popup_content_view(&self, popup: &Popup) -> Element<'_, Message> {
        match &popup.content {
            PopupContent::Calendar(calendar) => calendar.view(&self.theme, &self.popup_anim, 1.0),
            PopupContent::TrayMenu { address, path, .. } => {
                let entries = self
                    .tray
                    .entry(address)
                    .map(|e| e.menu.as_slice())
                    .unwrap_or_default();
                let level = daleph_tray::entries_at(entries, path);
                tray::menu_view(&self.theme, level, !path.is_empty(), 1.0)
            }
            PopupContent::System => {
                system::popup_view(&self.theme, &self.popup_anim, &self.system, &self.wifi, 1.0)
            }
        }
    }

    fn bar_view(&self, bar_idx: usize) -> Element<'_, Message> {
        let Some(bar) = self.bars.get(bar_idx) else {
            return Space::new(Length::Fill, Length::Fill).into();
        };
        let ctx = ViewContext {
            theme: &self.theme,
            anim: &bar.anim,
            tray: &self.tray,
            wifi: &self.wifi,
            system: &self.system,
            bar_idx,
        };
        let bar_content = self.bar_zones_row(bar, &ctx);
        let hairline = self.bar_hairline();
        let bg = ui::iced_color(self.theme.bar_background().background);

        container(column![bar_content, hairline])
            .width(Length::Fill)
            .height(Length::Fixed(self.theme.metrics.bar_height))
            .style(move |_theme| container::Style {
                background: Some(bg.into()),
                ..container::Style::default()
            })
            .into()
    }

    fn bar_zones_row<'a>(
        &'a self,
        bar: &'a BarState,
        ctx: &ViewContext<'_>,
    ) -> Element<'a, Message> {
        row![
            container(Self::zone(&bar.left, ctx))
                .width(Length::Fill)
                .center_y(Length::Fill),
            container(Self::zone(&bar.center, ctx)).center(Length::Fill),
            container(Self::zone(&bar.right, ctx))
                .width(Length::Fill)
                .align_x(Horizontal::Right)
                .center_y(Length::Fill),
        ]
        .height(Length::Fill)
        .padding([0.0, self.theme.metrics.padding])
        .into()
    }

    fn bar_hairline(&self) -> Element<'_, Message> {
        let hairline_color = ui::bar_border_color(&self.theme);
        container(Space::new(Length::Fill, Length::Fixed(1.0)))
            .width(Length::Fill)
            .height(Length::Fixed(1.0))
            .style(move |_theme| container::Style {
                background: Some(hairline_color.into()),
                ..container::Style::default()
            })
            .into()
    }

    fn zone<'a>(modules: &'a [Box<dyn Module>], ctx: &ViewContext<'_>) -> Element<'a, Message> {
        let mut r = row![]
            .spacing(ctx.theme.metrics.spacing)
            .align_y(Vertical::Center);
        for module in modules {
            r = r.push(module.view(ctx));
        }
        r.into()
    }
}
