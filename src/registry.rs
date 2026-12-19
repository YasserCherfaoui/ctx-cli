use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const REGISTRY_FILE_NAME: &str = "registry.toml";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Registry {
    #[serde(default)]
    pub projects: Vec<RegistryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegistryEntry {
    pub name: String,
    pub path: PathBuf,
}

impl Registry {
    pub fn upsert(&mut self, name: &str, path: &Path) {
        let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if let Some(existing) = self.projects.iter_mut().find(|e| e.path == canonical) {
            existing.name = name.to_string();
        } else {
            self.projects.push(RegistryEntry {
                name: name.to_string(),
                path: canonical,
            });
        }
        self.projects
            .sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.path.cmp(&b.path)));
    }

    pub fn prune_missing<F>(&mut self, mut is_valid: F) -> usize
    where
        F: FnMut(&Path) -> bool,
    {
        let before = self.projects.len();
        self.projects.retain(|entry| is_valid(&entry.path));
        before - self.projects.len()
    }
}

pub fn default_registry_path() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("", "", "ctx")
        .context("Could not determine OS config directory for ctx registry")?;
    Ok(dirs.config_dir().join(REGISTRY_FILE_NAME))
}

pub fn load_from_path(path: &Path) -> Result<Registry> {
    if !path.exists() {
        return Ok(Registry::default());
    }
    let raw = fs::read_to_string(path)
        .with_context(|| format!("Failed to read registry {}", path.display()))?;
    toml::from_str(&raw).with_context(|| format!("Failed to parse registry {}", path.display()))
}

pub fn save_to_path(path: &Path, registry: &Registry) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory {}", parent.display()))?;
    }
    let serialized = toml::to_string_pretty(registry).context("Failed to serialize registry")?;
    fs::write(path, serialized)
        .with_context(|| format!("Failed to write registry {}", path.display()))?;
    Ok(())
}

pub fn register_project(name: &str, path: &Path) -> Result<PathBuf> {
    let reg_path = default_registry_path()?;
    register_project_at(&reg_path, name, path)?;
    Ok(reg_path)
}

pub fn register_project_at(reg_path: &Path, name: &str, path: &Path) -> Result<()> {
    let mut registry = load_from_path(reg_path)?;
    registry.upsert(name, path);
    save_to_path(reg_path, &registry)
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
        let dir = std::env::temp_dir().join(format!("ctx-reg-test-{label}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn registry_add_deduplicate_and_prune() {
        let temp = make_temp_dir("crud");
        let reg_path = temp.join("registry.toml");
        let proj_a = temp.join("proj-a");
        let proj_b = temp.join("proj-b");
        fs::create_dir_all(&proj_a).unwrap();
        fs::create_dir_all(&proj_b).unwrap();

        register_project_at(&reg_path, "alpha", &proj_a).unwrap();
        register_project_at(&reg_path, "alpha-renamed", &proj_a).unwrap();
        register_project_at(&reg_path, "beta", &proj_b).unwrap();

        let mut loaded = load_from_path(&reg_path).unwrap();
        assert_eq!(loaded.projects.len(), 2);
        assert_eq!(loaded.projects[0].name, "alpha-renamed");
        assert_eq!(loaded.projects[1].name, "beta");

        let pruned = loaded.prune_missing(|p| p == fs::canonicalize(&proj_a).unwrap());
        assert_eq!(pruned, 1);
        assert_eq!(loaded.projects.len(), 1);
        assert_eq!(loaded.projects[0].name, "alpha-renamed");

        let _ = fs::remove_dir_all(&temp);
    }
}
