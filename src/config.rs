use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub whitelist: Vec<String>,
    #[serde(default)]
    pub ignore_patterns: Vec<String>,
}

impl Config {
    pub fn load(repo_path: &Path) -> Result<Self> {
        let config_path = repo_path.join(".reaper.toml");
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Config::default())
        }
    }

    pub fn is_whitelisted(&self, name: &str) -> bool {
        self.whitelist.iter().any(|w| w == name)
    }
}
