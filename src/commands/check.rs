use anyhow::{Context, Result};
use std::env;

use crate::config::{self, Config};
use crate::secrets;

#[derive(Debug, PartialEq, Eq)]
pub struct CheckItem {
    pub kind: &'static str,
    pub key: String,
    pub ok: bool,
    pub detail: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CheckReport {
    pub items: Vec<CheckItem>,
}

impl CheckReport {
    pub fn all_ok(&self) -> bool {
        self.items.iter().all(|item| item.ok)
    }

    pub fn format(&self, cfg: &Config) -> String {
        let mut lines = vec![format!(
            "Checking \"{}\" (env: {}):",
            cfg.project, cfg.active_env
        )];

        if self.items.is_empty() {
            lines.push("  (no required_keys or required_secrets configured)".to_string());
            return lines.join("\n");
        }

        for item in &self.items {
            let status = if item.ok { "ok" } else { "missing" };
            lines.push(format!(
                "  [{status}] {} {} ({})",
                item.kind, item.key, item.detail
            ));
        }

        lines.join("\n")
    }
}

pub fn evaluate<F>(cfg: &Config, mut fetch_secret: F) -> Result<CheckReport>
where
    F: FnMut(&str, &str, &str) -> Result<String>,
{
    let env_cfg = cfg.active_env_config()?;
    let mut items = Vec::new();

    for key in &cfg.required_keys {
        if env_cfg.settings.contains_key(key) {
            items.push(CheckItem {
                kind: "setting",
                key: key.clone(),
                ok: true,
                detail: "present in ctx.toml",
            });
        } else {
            items.push(CheckItem {
                kind: "setting",
                key: key.clone(),
                ok: false,
                detail: "missing from ctx.toml",
            });
        }
    }

    for key in &cfg.required_secrets {
        if !env_cfg.secret_keys.contains(key) {
            items.push(CheckItem {
                kind: "secret",
                key: key.clone(),
                ok: false,
                detail: "not declared in secret_keys",
            });
        } else if fetch_secret(&cfg.project, &cfg.active_env, key).is_ok() {
            items.push(CheckItem {
                kind: "secret",
                key: key.clone(),
                ok: true,
                detail: "present in OS Keychain",
            });
        } else {
            items.push(CheckItem {
                kind: "secret",
                key: key.clone(),
                ok: false,
                detail: "missing from OS Keychain",
            });
        }
    }

    Ok(CheckReport { items })
}

pub fn run() -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;
    let report = evaluate(&cfg, secrets::get_secret)?;
    println!("{}", report.format(&cfg));

    if !report.all_ok() {
        std::process::exit(1);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    #[test]
    fn check_passes_when_all_required_present() {
        let mut cfg = Config::new("demo".to_string());
        cfg.required_keys.insert("API_URL".to_string());
        cfg.required_secrets.insert("API_SECRET".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("API_URL".to_string(), "http://localhost:3000".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("API_SECRET".to_string());

        let report = evaluate(&cfg, |_, _, _| Ok("super-secret".to_string())).unwrap();
        assert!(report.all_ok());

        let text = report.format(&cfg);
        assert!(text.contains("[ok] setting API_URL"));
        assert!(text.contains("[ok] secret API_SECRET"));
        assert!(!text.contains("super-secret"));
    }

    #[test]
    fn check_fails_when_setting_or_secret_missing() {
        let mut cfg = Config::new("demo".to_string());
        cfg.required_keys.insert("API_URL".to_string());
        cfg.required_secrets.insert("UNDECLARED".to_string());
        cfg.required_secrets.insert("MISSING_IN_KC".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("MISSING_IN_KC".to_string());

        let report = evaluate(&cfg, |_, _, _| Err(anyhow!("not found"))).unwrap();
        assert!(!report.all_ok());

        let text = report.format(&cfg);
        assert!(text.contains("[missing] setting API_URL"));
        assert!(text.contains("[missing] secret UNDECLARED (not declared in secret_keys)"));
        assert!(text.contains("[missing] secret MISSING_IN_KC (missing from OS Keychain)"));
    }
}
