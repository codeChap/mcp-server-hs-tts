mod config;
mod server;

use anyhow::{Context, Result};
use rmcp::{ServiceExt, transport::stdio};
use std::path::PathBuf;

use config::Config;
use server::HsTtsServer;

fn config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".into());
    PathBuf::from(home)
        .join(".config")
        .join("mcp-server-hs-tts")
        .join("config.toml")
}

#[tokio::main]
async fn main() -> Result<()> {
    let path = config_path();
    let content = std::fs::read_to_string(&path).with_context(|| {
        format!(
            "Failed to read config file: {}\n\
             Create it with your Home Assistant details.\n\
             Example:\n\n\
             url = \"http://192.168.0.114:8123\"\n\
             token = \"your-long-lived-access-token\"\n\
             tts_service = \"tts/cloud_say\"",
            path.display()
        )
    })?;

    let config: Config =
        toml::from_str(&content).with_context(|| "Failed to parse config.toml")?;

    let server = HsTtsServer::new(config);
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
