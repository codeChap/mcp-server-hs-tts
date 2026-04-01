use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub url: String,
    pub token: String,
    #[serde(default = "default_tts_service")]
    pub tts_service: String,
    #[serde(default = "default_tts_entity")]
    pub tts_entity: String,
}

fn default_tts_service() -> String {
    "tts/speak".into()
}

fn default_tts_entity() -> String {
    "tts.home_assistant_cloud".into()
}
