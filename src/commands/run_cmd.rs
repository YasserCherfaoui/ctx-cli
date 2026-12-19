use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::env;
use std::process::Command;

use crate::config::{self, Config};
use crate::secrets;

pub fn collect_env_vars<F>(cfg: &Config, mut fetch_secret: F) -> Result<BTreeMap<String, String>>
where
    F: FnMut(&str, &str, &str) -> Result<String>,
{
    let env_cfg = cfg.active_env_config()?;
    let mut vars = env_cfg.settings.clone();

    for key in &env_cfg.secret_keys {
        let value = fetch_secret(&cfg.project, &cfg.active_env, key)?;
        vars.insert(key.clone(), value);
    }

    Ok(vars)
}

pub fn run(command: Vec<String>) -> Result<()> {
    if command.is_empty() {
        bail!("No command provided. Usage: `ctx run -- <command> [args...]`.");
    }

    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;
    let vars = collect_env_vars(&cfg, secrets::get_secret)?;

    let status = Command::new(&command[0])
        .args(&command[1..])
        .envs(&vars)
        .status()
        .with_context(|| format!("Failed to execute '{}'", command[0]))?;

    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_env_vars_merges_settings_and_fetched_secrets() {
        let mut cfg = Config::new("demo".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("API_URL".to_string(), "http://localhost:3000".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("API_SECRET".to_string());

        let vars = collect_env_vars(&cfg, |proj, env, key| {
            assert_eq!(proj, "demo");
            assert_eq!(env, "dev");
            assert_eq!(key, "API_SECRET");
            Ok("injected-secret".to_string())
        })
        .unwrap();

        assert_eq!(vars.get("API_URL").map(String::as_str), Some("http://localhost:3000"));
        assert_eq!(vars.get("API_SECRET").map(String::as_str), Some("injected-secret"));
    }
}
