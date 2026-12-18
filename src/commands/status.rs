use anyhow::{Context, Result};
use std::env;

use crate::config::{self, Config};

pub fn format_status(cfg: &Config) -> String {
    let mut lines = vec![
        format!("Project: {}", cfg.project),
        format!("Environment: {}", cfg.active_env),
        "Settings:".to_string(),
    ];

    if let Some(env_cfg) = cfg.envs.get(&cfg.active_env) {
        if env_cfg.settings.is_empty() && env_cfg.secret_keys.is_empty() {
            lines.push("  (none)".to_string());
        } else {
            for (k, v) in &env_cfg.settings {
                lines.push(format!("  {k} = {v} ({})", config::CONFIG_FILE_NAME));
            }
            for secret_key in &env_cfg.secret_keys {
                lines.push(format!("  {secret_key} = [stored in OS Keychain]"));
            }
        }
    } else {
        lines.push("  (none)".to_string());
    }

    lines.join("\n")
}

pub fn run() -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;
    println!("{}", format_status(&cfg));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_lists_plain_settings_and_masks_secrets() {
        let mut cfg = Config::new("demo".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("API_URL".to_string(), "http://localhost:8080".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("JWT_SECRET".to_string());

        let out = format_status(&cfg);
        assert!(out.contains("Project: demo"));
        assert!(out.contains("Environment: dev"));
        assert!(out.contains("API_URL = http://localhost:8080 (ctx.toml)"));
        assert!(out.contains("JWT_SECRET = [stored in OS Keychain]"));
    }
}
