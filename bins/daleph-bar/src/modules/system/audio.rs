use super::audio_items::{app_stream_card, audio_device_button};
use super::icons::{icon_mic, icon_volume};
use super::messages::SystemMessage;
use super::palette::{percent_str, short_device_name, Palette};
use super::slider::{slider_row, SliderSpec};
use super::state::SystemState;
use super::widgets::section_label;
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use iced::widget::{column, container, text};
use iced::{Element, Length, Padding};

pub(super) fn audio_view<'a>(
    theme: &ThemeConfig,
    sys: &'a SystemState,
    p: &Palette,
) -> Element<'a, Message> {
    let mut list = column![master_sliders_card(sys, p)]
        .spacing(p.px(8.0))
        .width(Length::Fill);

    list = push_streams_section(list, sys, p);
    list = push_sinks_section(list, sys, p);
    list = push_sources_section(list, sys, p);

    let padded = container(list).width(Length::Fill).padding(Padding {
        top: 0.0,
        right: p.px(8.0),
        bottom: 0.0,
        left: 0.0,
    });
    ui::themed_scrollable(padded, theme, p.alpha)
}

fn master_sliders_card<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let out_label = sys
        .audio
        .active_sink_label()
        .map(|s| format!("Output · {}", short_device_name(s, 26)))
        .unwrap_or_else(|| "Output".to_string());
    let in_label = sys
        .audio
        .active_source_label()
        .map(|s| format!("Microphone · {}", short_device_name(s, 22)))
        .unwrap_or_else(|| "Microphone".to_string());

    let sliders = column![
        labeled_slider(&out_label, output_slider(sys, p), p),
        labeled_slider(&in_label, input_slider(sys, p), p),
    ]
    .spacing(p.px(10.0))
    .width(Length::Fill);

    let style = p.card_style(p.surface, p.surface_border);
    container(sliders)
        .width(Length::Fill)
        .padding([p.px(10.0), p.px(12.0)])
        .style(move |_theme| style)
        .into()
}

fn labeled_slider<'a>(
    label: &str,
    slider: Element<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    column![
        text(label.to_string())
            .size(p.px(11.0))
            .font(ui::font_medium())
            .shaping(text::Shaping::Advanced)
            .wrapping(text::Wrapping::None)
            .color(p.secondary),
        slider,
    ]
    .spacing(p.px(3.0))
    .width(Length::Fill)
    .into()
}

fn output_slider<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let pct = (sys.audio.output_volume * 100.0).round() as u32;
    slider_row(
        SliderSpec {
            icon: icon_volume(sys.audio.output_volume, sys.audio.output_muted),
            active: !sys.audio.output_muted,
            on_icon_click: Some(Message::System(SystemMessage::OutputMuteToggle)),
            range: 0.0..=100.0,
            value: (sys.audio.output_volume * 100.0).round().clamp(0.0, 100.0),
            on_change: |v| Message::System(SystemMessage::OutputVolumeChanged(v / 100.0)),
            readout: percent_str(pct),
        },
        p,
    )
}

fn input_slider<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let pct = (sys.audio.input_volume * 100.0).round() as u32;
    slider_row(
        SliderSpec {
            icon: icon_mic(sys.audio.input_muted),
            active: !sys.audio.input_muted,
            on_icon_click: Some(Message::System(SystemMessage::InputMuteToggle)),
            range: 0.0..=100.0,
            value: (sys.audio.input_volume * 100.0).round().clamp(0.0, 100.0),
            on_change: |v| Message::System(SystemMessage::InputVolumeChanged(v / 100.0)),
            readout: percent_str(pct),
        },
        p,
    )
}

fn push_streams_section<'a>(
    mut list: iced::widget::Column<'a, Message>,
    sys: &'a SystemState,
    p: &Palette,
) -> iced::widget::Column<'a, Message> {
    let heading = if sys.audio.streams.is_empty() {
        "Applications".to_string()
    } else {
        format!("Applications ({})", sys.audio.streams.len())
    };
    list = list.push(section_label(&heading, p));
    if sys.audio.streams.is_empty() {
        return list.push(empty_streams_card(p));
    }
    for stream in &sys.audio.streams {
        list = list.push(app_stream_card(stream, p));
    }
    list
}

fn empty_streams_card<'a>(p: &Palette) -> Element<'a, Message> {
    let style = p.card_style(p.surface, p.surface_border);
    container(
        text("No applications currently playing audio.")
            .size(p.px(12.0))
            .shaping(text::Shaping::Advanced)
            .color(p.muted_fg),
    )
    .width(Length::Fill)
    .padding([p.px(10.0), p.px(12.0)])
    .style(move |_theme| style)
    .into()
}

fn push_sinks_section<'a>(
    mut list: iced::widget::Column<'a, Message>,
    sys: &SystemState,
    p: &Palette,
) -> iced::widget::Column<'a, Message> {
    list = list.push(section_label("Output devices", p));
    if sys.audio.sinks.is_empty() {
        return list.push(
            text("No output devices reported.")
                .size(p.px(12.0))
                .shaping(text::Shaping::Advanced)
                .color(p.muted_fg),
        );
    }
    for sink in &sys.audio.sinks {
        list = list.push(audio_device_button(
            icon_volume(0.8, false),
            &sink.description,
            sink.is_default,
            Message::System(SystemMessage::SelectAudioSink(sink.id)),
            p,
        ));
    }
    list
}

fn push_sources_section<'a>(
    mut list: iced::widget::Column<'a, Message>,
    sys: &SystemState,
    p: &Palette,
) -> iced::widget::Column<'a, Message> {
    if sys.audio.sources.is_empty() {
        return list;
    }
    list = list.push(section_label("Input devices", p));
    for source in &sys.audio.sources {
        list = list.push(audio_device_button(
            icon_mic(false),
            &source.description,
            source.is_default,
            Message::System(SystemMessage::SelectAudioSource(source.id)),
            p,
        ));
    }
    list
}
