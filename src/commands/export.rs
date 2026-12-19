use anyhow::{bail, Context, Result};
use clap::ValueEnum;
use serde::Serialize;
use std::collections::BTreeMap;
use std::env;

use crate::config::{self, Config};
use crate::secrets;

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum ExportFormat {
    Json,
    Env,
}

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

fn escape_env_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn export_env<F>(cfg: &Config, include_secrets: bool, mut fetch_secret: F) -> Result<String>
where
    F: FnMut(&str, &str, &str) -> Result<String>,
{
    let env_cfg = cfg.active_env_config()?;
    let mut vars = env_cfg.settings.clone();

    if include_secrets {
        for key in &env_cfg.secret_keys {
            let value = fetch_secret(&cfg.project, &cfg.active_env, key)?;
            vars.insert(key.clone(), value);
        }
    }

    let lines = vars
        .iter()
        .map(|(k, v)| format!("{k}=\"{}\"", escape_env_value(v)))
        .collect::<Vec<_>>();
    Ok(lines.join("\n"))
}

pub fn run(json: bool, format: Option<ExportFormat>, include_secrets: bool) -> Result<()> {
    let resolved = match (json, format) {
        (true, Some(ExportFormat::Env)) => {
            bail!("Cannot combine `--json` with `--format env`.");
        }
        (true, _) | (false, Some(ExportFormat::Json)) => ExportFormat::Json,
        (false, Some(ExportFormat::Env)) => ExportFormat::Env,
        (false, None) => {
            bail!("Specify an export format, e.g. `ctx export --json` or `ctx export --format env`.");
        }
    };

    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;

    match resolved {
        ExportFormat::Json => {
            if include_secrets {
                bail!("`--include-secrets` is only supported with `--format env`.");
            }
            println!("{}", export_json(&cfg)?);
        }
        ExportFormat::Env => {
            let output = export_env(&cfg, include_secrets, secrets::get_secret)?;
            if !output.is_empty() {
                println!("{output}");
            }
        }
    }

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

    #[test]
    fn export_env_formats_and_excludes_secrets_by_default() {
        let mut cfg = Config::new("alpha".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("API_URL".to_string(), "http://localhost:3000".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("GREETING".to_string(), "hello \"world\"\nline2".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("API_TOKEN".to_string());

        let out = export_env(&cfg, false, |_, _, _| {
            panic!("secret fetcher should not be called when include_secrets is false")
        })
        .unwrap();

        assert_eq!(
            out,
            "API_URL=\"http://localhost:3000\"\nGREETING=\"hello \\\"world\\\"\\nline2\""
        );
        assert!(!out.contains("API_TOKEN"));
    }

    #[test]
    fn export_env_includes_secrets_when_requested() {
        let mut cfg = Config::new("alpha".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("API_URL".to_string(), "http://localhost:3000".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("API_TOKEN".to_string());

        let out = export_env(&cfg, true, |proj, env, key| {
            assert_eq!((proj, env, key), ("alpha", "dev", "API_TOKEN"));
            Ok("s3cr3t".to_string())
        })
        .unwrap();

        assert_eq!(
            out,
            "API_TOKEN=\"s3cr3t\"\nAPI_URL=\"http://localhost:3000\""
        );
    }
}
