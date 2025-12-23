use config::{Config, ConfigError, File};
use serde::Deserialize;
use std::path::PathBuf;

fn config_path() -> PathBuf {
    let home = std::env::var("HOME").expect("HOME environment variable not set");
    PathBuf::from(home)
        .join(".config")
        .join("cinecli")
        .join("config.toml")
}

#[derive(Debug, Deserialize, Default)]
pub struct CineCliConfig {
    pub api_key: Option<String>,
    pub timeout: Option<u64>,
}

pub fn load_config() -> Result<CineCliConfig, ConfigError> {
    let path = config_path();
    if !path.exists() {
        return Ok(CineCliConfig::default());
    }

    let settings = Config::builder().add_source(File::from(path)).build()?;

    settings.try_deserialize()
}
