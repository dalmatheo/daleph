#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioStream {
    pub id: u32,
    pub app_name: String,
    pub media_name: Option<String>,
    pub volume: f32,
    pub muted: bool,
    pub running: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AudioStatus {
    pub available: bool,
    pub output_volume: f32,
    pub output_muted: bool,
    pub input_volume: f32,
    pub input_muted: bool,
    pub sinks: Vec<AudioDevice>,
    pub sources: Vec<AudioDevice>,
    pub streams: Vec<AudioStream>,
}

impl AudioStatus {
    pub fn active_sink_label(&self) -> Option<&str> {
        self.sinks
            .iter()
            .find(|s| s.is_default)
            .map(|s| s.description.as_str())
    }

    pub fn active_source_label(&self) -> Option<&str> {
        self.sources
            .iter()
            .find(|s| s.is_default)
            .map(|s| s.description.as_str())
    }
}
