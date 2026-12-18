use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::env;

use crate::config::{self, Config};

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ExportPayload {
    pub project: String,
    pub env: String,
    pub config: BTreeMap<String, String>,
    pub secrets_available: Vec<String>,
}

impl ExportPayload {
    pub fn from_config(cfg: &Config) -> Result<Self> {
        let env_cfg = cfg.active_env_config()?;
        Ok(Self {
            project: cfg.project.clone(),
            env: cfg.active_env.clone(),
            config: env_cfg.settings.clone(),
            secrets_available: env_cfg.secret_keys.iter().cloned().collect(),
        })
    }
}

pub fn export_json(cfg: &Config) -> Result<String> {
    let payload = ExportPayload::from_config(cfg)?;
    serde_json::to_string_pretty(&payload).context("Failed to serialize export payload to JSON")
}

pub fn run(json: bool) -> Result<()> {
    if !json {
        bail!("Specify an export format, e.g. `ctx export --json`.");
    }

    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;
    println!("{}", export_json(&cfg)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_json_matches_schema_and_omits_secret_values() {
        let mut cfg = Config::new("alpha".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("LOG_LEVEL".to_string(), "debug".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("API_TOKEN".to_string());

        let raw = export_json(&cfg).unwrap();
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();

        assert_eq!(value["project"], "alpha");
        assert_eq!(value["env"], "dev");
        assert_eq!(value["config"]["LOG_LEVEL"], "debug");
        assert_eq!(value["secrets_available"], serde_json::json!(["API_TOKEN"]));
        assert!(value.get("secrets").is_none());
    }
}
