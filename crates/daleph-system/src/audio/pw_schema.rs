use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub(super) struct PwObject {
    #[serde(default)]
    pub id: Option<u32>,
    #[serde(rename = "type", default)]
    pub obj_type: String,
    #[serde(default)]
    pub props: Option<PwMetaProps>,
    #[serde(default)]
    pub metadata: Vec<PwMetadataEntry>,
    #[serde(default)]
    pub info: Option<PwNodeInfo>,
}

#[derive(Deserialize)]
pub(super) struct PwMetaProps {
    #[serde(rename = "metadata.name", default)]
    pub metadata_name: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct PwMetadataEntry {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub value: Value,
}

#[derive(Deserialize)]
pub(super) struct PwNodeInfo {
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub props: Option<PwNodeProps>,
    #[serde(default)]
    pub params: Option<PwNodeParams>,
}

#[derive(Deserialize)]
pub(super) struct PwNodeProps {
    #[serde(rename = "media.class", default)]
    pub media_class: Option<String>,
    #[serde(rename = "node.name", default)]
    pub node_name: Option<String>,
    #[serde(rename = "node.description", default)]
    pub node_description: Option<String>,
    #[serde(rename = "node.nick", default)]
    pub node_nick: Option<String>,
    #[serde(rename = "application.name", default)]
    pub application_name: Option<String>,
    #[serde(rename = "media.name", default)]
    pub media_name: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct PwNodeParams {
    #[serde(rename = "Props", default)]
    pub props: Vec<PwPropEntry>,
}

#[derive(Deserialize)]
pub(super) struct PwPropEntry {
    #[serde(default)]
    pub mute: Option<bool>,
    #[serde(default)]
    pub volume: Option<f64>,
    #[serde(rename = "channelVolumes", default)]
    pub channel_volumes: Option<Vec<f64>>,
}
