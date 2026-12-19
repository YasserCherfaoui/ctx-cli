use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE_NAME: &str = "ctx.toml";
pub const DEFAULT_ENV: &str = "dev";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub project: String,
    pub active_env: String,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub required_keys: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub required_secrets: BTreeSet<String>,
    #[serde(default)]
    pub envs: BTreeMap<String, EnvConfig>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EnvConfig {
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    #[serde(default)]
    pub secret_keys: BTreeSet<String>,
}

impl Config {
    pub fn new(project: String) -> Self {
        let mut envs = BTreeMap::new();
        envs.insert(DEFAULT_ENV.to_string(), EnvConfig::default());
        Self {
            project,
            active_env: DEFAULT_ENV.to_string(),
            required_keys: BTreeSet::new(),
            required_secrets: BTreeSet::new(),
            envs,
        }
    }

    pub fn active_env_config(&self) -> Result<&EnvConfig> {
        self.envs.get(&self.active_env).with_context(|| {
            format!(
                "Active environment '{}' is missing from {CONFIG_FILE_NAME}.",
                self.active_env
            )
        })
    }

    pub fn active_env_config_mut(&mut self) -> &mut EnvConfig {
        self.envs.entry(self.active_env.clone()).or_default()
    }

    pub fn switch_env(&mut self, env: &str) -> String {
        let previous = std::mem::replace(&mut self.active_env, env.to_string());
        self.envs.entry(env.to_string()).or_default();
        previous
    }
}

pub fn config_path(dir: &Path) -> PathBuf {
    dir.join(CONFIG_FILE_NAME)
}

pub fn find_config_path(start_dir: &Path) -> Option<PathBuf> {
    start_dir
        .ancestors()
        .map(config_path)
        .find(|candidate| candidate.is_file())
}

pub fn resolve_project_name(dir: &Path, explicit_name: Option<String>) -> Result<String> {
    if let Some(name) = explicit_name {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            bail!("Project name cannot be empty.");
        }
        return Ok(trimmed.to_string());
    }

    dir.file_name()
        .and_then(|n| n.to_str())
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .context("Could not determine project name from current directory; pass --name <project-name>.")
}

pub fn init_at(dir: &Path, explicit_name: Option<String>) -> Result<(Config, PathBuf)> {
    let path = config_path(dir);
    if path.exists() {
        bail!(
            "{} already exists in {}. Refusing to overwrite.",
            CONFIG_FILE_NAME,
            dir.display()
        );
    }

    let project = resolve_project_name(dir, explicit_name)?;
    let config = Config::new(project);
    save_to_path(&path, &config)?;
    Ok((config, path))
}

pub fn load_from_path(path: &Path) -> Result<Config> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    toml::from_str(&contents).with_context(|| format!("Failed to parse {}", path.display()))
}

pub fn load_from_dir(start_dir: &Path) -> Result<(Config, PathBuf)> {
    let path = find_config_path(start_dir).with_context(|| {
        format!(
            "No {CONFIG_FILE_NAME} found in {} or any parent directory. Run `ctx init` first.",
            start_dir.display()
        )
    })?;

    let config = load_from_path(&path)?;
    Ok((config, path))
}

pub fn save_to_path(path: &Path, config: &Config) -> Result<()> {
    let serialized =
        toml::to_string_pretty(config).context("Failed to serialize configuration to TOML")?;
    fs::write(path, serialized).with_context(|| format!("Failed to write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ctx-test-{label}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn init_creates_default_config_and_refuses_overwrite() {
        let dir = make_temp_dir("init");
        let (cfg, path) = init_at(&dir, Some("demo-app".to_string())).unwrap();

        assert!(path.exists());
        assert_eq!(cfg.project, "demo-app");
        assert_eq!(cfg.active_env, "dev");
        assert!(cfg.envs.contains_key("dev"));

        let err = init_at(&dir, Some("other-app".to_string())).unwrap_err();
        assert!(err.to_string().contains("already exists"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn init_defaults_project_name_to_dir_name() {
        let dir = make_temp_dir("folder-name");
        let expected = dir.file_name().unwrap().to_string_lossy().to_string();
        let (cfg, _) = init_at(&dir, None).unwrap();

        assert_eq!(cfg.project, expected);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn switch_env_creates_missing_env_and_preserves_others() {
        let mut cfg = Config::new("my-proj".to_string());
        cfg.active_env_config_mut()
            .settings
            .insert("API_URL".to_string(), "http://localhost:3000".to_string());

        let old = cfg.switch_env("staging");
        assert_eq!(old, "dev");
        assert_eq!(cfg.active_env, "staging");
        assert!(cfg.envs.contains_key("staging"));

        cfg.active_env_config_mut()
            .settings
            .insert("API_URL".to_string(), "https://staging.example.com".to_string());

        let old2 = cfg.switch_env("dev");
        assert_eq!(old2, "staging");
        assert_eq!(
            cfg.envs["dev"].settings.get("API_URL").map(String::as_str),
            Some("http://localhost:3000")
        );
        assert_eq!(
            cfg.envs["staging"].settings.get("API_URL").map(String::as_str),
            Some("https://staging.example.com")
        );
    }

    #[test]
    fn config_round_trips_through_toml() {
        let dir = make_temp_dir("roundtrip");
        let (mut cfg, path) = init_at(&dir, Some("roundtrip".to_string())).unwrap();
        cfg.active_env_config_mut()
            .settings
            .insert("PORT".to_string(), "8080".to_string());
        cfg.active_env_config_mut()
            .secret_keys
            .insert("API_KEY".to_string());
        cfg.required_keys.insert("PORT".to_string());
        cfg.required_secrets.insert("API_KEY".to_string());

        save_to_path(&path, &cfg).unwrap();
        let (loaded, _) = load_from_dir(&dir).unwrap();
        assert_eq!(cfg, loaded);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_from_dir_walks_up_parent_directories() {
        let root = make_temp_dir("discovery");
        let nested = root.join("apps").join("web").join("src");
        fs::create_dir_all(&nested).unwrap();

        let (expected_cfg, expected_path) = init_at(&root, Some("monorepo".to_string())).unwrap();
        let (loaded_cfg, found_path) = load_from_dir(&nested).unwrap();

        assert_eq!(found_path, expected_path);
        assert_eq!(loaded_cfg, expected_cfg);

        let _ = fs::remove_dir_all(&root);
    }
}
