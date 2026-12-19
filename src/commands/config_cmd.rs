use anyhow::{bail, Context, Result};
use std::env;

use crate::config::{self, Config};
use crate::secrets;

pub fn run_set(key: String, value: String, secret: bool) -> Result<()> {
    let key = key.trim();
    if key.is_empty() {
        bail!("Key cannot be empty.");
    }

    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (mut cfg, path) = config::load_from_dir(&cwd)?;
    let project = cfg.project.clone();
    let active_env = cfg.active_env.clone();

    if secret {
        secrets::set_secret(&project, &active_env, key, &value)?;
        let env_cfg = cfg.active_env_config_mut();
        env_cfg.settings.remove(key);
        env_cfg.secret_keys.insert(key.to_string());
        config::save_to_path(&path, &cfg)?;
        println!("Set secret {key} = ******** in OS Keychain ({project}:{active_env})");
    } else {
        let env_cfg = cfg.active_env_config_mut();
        env_cfg.settings.insert(key.to_string(), value.clone());
        config::save_to_path(&path, &cfg)?;
        println!(
            "Set {key} = {value} in {} ({active_env})",
            config::CONFIG_FILE_NAME
        );
    }

    Ok(())
}

pub fn run_get(key: String, secret: bool) -> Result<()> {
    let key = key.trim();
    if key.is_empty() {
        bail!("Key cannot be empty.");
    }

    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;

    if secret {
        let value = secrets::get_secret(&cfg.project, &cfg.active_env, key)?;
        println!("{value}");
    } else {
        let env_cfg = cfg.active_env_config()?;
        match env_cfg.settings.get(key) {
            Some(value) => println!("{value}"),
            None => {
                if env_cfg.secret_keys.contains(key) {
                    bail!(
                        "'{key}' is stored as a secret in environment '{}'. Run `ctx get {key} --secret` to retrieve it.",
                        cfg.active_env
                    );
                }
                bail!(
                    "Key '{key}' not found in environment '{}'.",
                    cfg.active_env
                );
            }
        }
    }

    Ok(())
}

pub fn unset_setting(cfg: &mut Config, key: &str) -> Result<()> {
    let active_env = cfg.active_env.clone();
    let env_cfg = cfg.active_env_config_mut();
    if env_cfg.settings.remove(key).is_some() {
        return Ok(());
    }
    if env_cfg.secret_keys.contains(key) {
        bail!(
            "'{key}' is stored as a secret in environment '{active_env}'. Run `ctx unset {key} --secret` to remove it."
        );
    }
    bail!("Key '{key}' not found in environment '{active_env}'.")
}

pub fn unset_secret_key(cfg: &mut Config, key: &str) -> Result<()> {
    let active_env = cfg.active_env.clone();
    let env_cfg = cfg.active_env_config_mut();
    if !env_cfg.secret_keys.remove(key) {
        bail!("Secret '{key}' not found in environment '{active_env}'.");
    }
    Ok(())
}

pub fn run_unset(key: String, secret: bool) -> Result<()> {
    let key = key.trim();
    if key.is_empty() {
        bail!("Key cannot be empty.");
    }

    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (mut cfg, path) = config::load_from_dir(&cwd)?;
    let project = cfg.project.clone();
    let active_env = cfg.active_env.clone();

    if secret {
        unset_secret_key(&mut cfg, key)?;
        secrets::delete_secret(&project, &active_env, key)?;
        config::save_to_path(&path, &cfg)?;
        println!("Unset secret {key} from OS Keychain ({project}:{active_env})");
    } else {
        unset_setting(&mut cfg, key)?;
        config::save_to_path(&path, &cfg)?;
        println!("Unset {key} from {} ({active_env})", config::CONFIG_FILE_NAME);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_setting_removes_plain_key_and_errors_if_missing() {
        let mut cfg = Config::new("demo".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("PORT".to_string(), "3000".to_string());

        unset_setting(&mut cfg, "PORT").unwrap();
        assert!(!cfg.active_env_config().unwrap().settings.contains_key("PORT"));

        let err = unset_setting(&mut cfg, "PORT").unwrap_err();
        assert!(err.to_string().contains("not found"));
    }

    #[test]
    fn unset_setting_hints_when_key_is_secret() {
        let mut cfg = Config::new("demo".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("API_KEY".to_string());

        let err = unset_setting(&mut cfg, "API_KEY").unwrap_err();
        assert!(err.to_string().contains("--secret"));
    }

    #[test]
    fn unset_secret_key_removes_secret_entry() {
        let mut cfg = Config::new("demo".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("API_KEY".to_string());

        unset_secret_key(&mut cfg, "API_KEY").unwrap();
        assert!(
            !cfg.active_env_config()
                .unwrap()
                .secret_keys
                .contains("API_KEY")
        );

        let err = unset_secret_key(&mut cfg, "API_KEY").unwrap_err();
        assert!(err.to_string().contains("not found"));
    }
}
