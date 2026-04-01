use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::tool::ToolRouter,
    handler::server::wrapper::Parameters,
    model::*,
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::config::Config;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SpeakParams {
    #[schemars(description = "The message to speak aloud")]
    pub message: String,
    #[schemars(description = "The media_player entity ID (e.g. media_player.kitchen_speaker)")]
    pub entity_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListSpeakersParams {}

#[derive(Clone)]
pub struct HsTtsServer {
    config: Config,
    client: reqwest::Client,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl HsTtsServer {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Speak a message aloud on a Home Assistant media player using text-to-speech")]
    async fn speak(
        &self,
        Parameters(p): Parameters<SpeakParams>,
    ) -> Result<CallToolResult, McpError> {
        let url = format!(
            "{}/api/services/{}",
            self.config.url.trim_end_matches('/'),
            self.config.tts_service
        );

        let body = serde_json::json!({
            "entity_id": self.config.tts_entity,
            "media_player_entity_id": p.entity_id,
            "message": p.message,
        });

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.config.token))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| McpError::internal_error(format!("HTTP request failed: {e}"), None))?;

        if resp.status().is_success() {
            Ok(CallToolResult::success(vec![Content::text(format!(
                "Spoke on {}: \"{}\"",
                p.entity_id, p.message
            ))]))
        } else {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            Ok(CallToolResult::error(vec![Content::text(format!(
                "HA returned {status}: {text}"
            ))]))
        }
    }

    #[tool(description = "List available media player entities from Home Assistant")]
    async fn list_speakers(
        &self,
        Parameters(_p): Parameters<ListSpeakersParams>,
    ) -> Result<CallToolResult, McpError> {
        let url = format!("{}/api/states", self.config.url.trim_end_matches('/'));

        let resp = self
            .client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.config.token))
            .send()
            .await
            .map_err(|e| McpError::internal_error(format!("HTTP request failed: {e}"), None))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Ok(CallToolResult::error(vec![Content::text(format!(
                "HA returned {status}: {text}"
            ))]));
        }

        let states: Vec<serde_json::Value> = resp
            .json()
            .await
            .map_err(|e| McpError::internal_error(format!("Failed to parse response: {e}"), None))?;

        let speakers: Vec<String> = states
            .iter()
            .filter(|s| {
                s["entity_id"]
                    .as_str()
                    .map_or(false, |id| id.starts_with("media_player."))
            })
            .map(|s| {
                let id = s["entity_id"].as_str().unwrap_or("unknown");
                let name = s["attributes"]["friendly_name"]
                    .as_str()
                    .unwrap_or("unnamed");
                format!("{id} - {name}")
            })
            .collect();

        if speakers.is_empty() {
            Ok(CallToolResult::success(vec![Content::text(
                "No media_player entities found.",
            )]))
        } else {
            Ok(CallToolResult::success(vec![Content::text(
                speakers.join("\n"),
            )]))
        }
    }
}

#[tool_handler]
impl ServerHandler for HsTtsServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("hs-tts", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "Home Assistant TTS MCP server. Speak messages on HA media players \
                 and list available speakers.",
            )
    }
}
