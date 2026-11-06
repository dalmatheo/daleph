use crate::app::state::App;
use crate::app::Message;
use crate::modules::system::SystemMessage;
use daleph_system::audio;
use iced::Task;
use std::time::Instant;

pub(super) fn refresh_audio_task() -> Task<Message> {
    Task::perform(audio::snapshot(), |st| {
        Message::System(SystemMessage::AudioEvent(st))
    })
}

impl App {
    pub(super) fn handle_system_audio(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::OutputVolumeChanged(vol) => self.change_output_volume(vol),
            SystemMessage::OutputMuteToggle => {
                self.system.audio.output_muted = !self.system.audio.output_muted;
                self.system.last_audio_edit = Some(Instant::now());
                Task::perform(audio::toggle_output_mute(), |_| Message::Noop)
            }
            SystemMessage::InputVolumeChanged(vol) => self.change_input_volume(vol),
            SystemMessage::InputMuteToggle => {
                self.system.audio.input_muted = !self.system.audio.input_muted;
                self.system.last_audio_edit = Some(Instant::now());
                Task::perform(audio::toggle_input_mute(), |_| Message::Noop)
            }
            SystemMessage::SelectAudioSink(id) => self.select_audio_sink(id),
            SystemMessage::SelectAudioSource(id) => self.select_audio_source(id),
            SystemMessage::StreamVolumeChanged(id, vol) => self.change_stream_volume(id, vol),
            SystemMessage::StreamMuteToggle(id) => self.toggle_stream_mute(id),
            _ => Task::none(),
        }
    }

    fn change_output_volume(&mut self, vol: f32) -> Task<Message> {
        let audio_st = &mut self.system.audio;
        let Some((clamped, unmute)) =
            apply_volume_step(&mut audio_st.output_volume, &mut audio_st.output_muted, vol)
        else {
            return Task::none();
        };
        self.system.last_audio_edit = Some(Instant::now());
        Task::perform(audio::set_output_volume(clamped, unmute), |_| Message::Noop)
    }

    fn change_input_volume(&mut self, vol: f32) -> Task<Message> {
        let audio_st = &mut self.system.audio;
        let Some((clamped, unmute)) =
            apply_volume_step(&mut audio_st.input_volume, &mut audio_st.input_muted, vol)
        else {
            return Task::none();
        };
        self.system.last_audio_edit = Some(Instant::now());
        Task::perform(audio::set_input_volume(clamped, unmute), |_| Message::Noop)
    }

    fn select_audio_sink(&mut self, id: u32) -> Task<Message> {
        for sink in &mut self.system.audio.sinks {
            sink.is_default = sink.id == id;
        }
        self.sys_action(None, async move {
            audio::set_default_device(id)
                .await
                .map(|()| "Audio output switched".into())
        })
    }

    fn select_audio_source(&mut self, id: u32) -> Task<Message> {
        for source in &mut self.system.audio.sources {
            source.is_default = source.id == id;
        }
        self.sys_action(None, async move {
            audio::set_default_device(id)
                .await
                .map(|()| "Microphone input switched".into())
        })
    }

    fn change_stream_volume(&mut self, id: u32, vol: f32) -> Task<Message> {
        let clamped = vol.clamp(0.0, 1.0);
        let mut unmute = false;
        if let Some(stream) = self.system.audio.streams.iter_mut().find(|s| s.id == id) {
            let Some((_, u)) = apply_volume_step(&mut stream.volume, &mut stream.muted, clamped)
            else {
                return Task::none();
            };
            unmute = u;
        }
        self.system.last_audio_edit = Some(Instant::now());
        Task::perform(audio::set_stream_volume(id, clamped, unmute), |_| {
            Message::Noop
        })
    }

    fn toggle_stream_mute(&mut self, id: u32) -> Task<Message> {
        if let Some(stream) = self.system.audio.streams.iter_mut().find(|s| s.id == id) {
            stream.muted = !stream.muted;
        }
        self.system.last_audio_edit = Some(Instant::now());
        Task::perform(audio::toggle_stream_mute(id), |_| Message::Noop)
    }
}

fn apply_volume_step(current: &mut f32, muted: &mut bool, vol: f32) -> Option<(f32, bool)> {
    let clamped = vol.clamp(0.0, 1.0);
    let new_pct = (clamped * 100.0).round() as u32;
    let old_pct = (*current * 100.0).round() as u32;
    let unmute = *muted && new_pct > 0;
    if new_pct == old_pct && !unmute {
        return None;
    }
    *current = clamped;
    if unmute {
        *muted = false;
    }
    Some((clamped, unmute))
}
