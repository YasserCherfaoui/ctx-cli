use anyhow::Result;

use crate::config;
use crate::registry;

pub fn run(prune: bool) -> Result<()> {
    let reg_path = registry::default_registry_path()?;
    let mut reg = registry::load_from_path(&reg_path)?;

    if prune {
        let removed = reg.prune_missing(|project_dir| config::config_path(project_dir).is_file());
        registry::save_to_path(&reg_path, &reg)?;
        println!("Pruned {removed} missing project(s) from registry.");
        return Ok(());
    }

    if reg.projects.is_empty() {
        println!("No projects registered yet. Run `ctx init` inside a project directory.");
        return Ok(());
    }

    for entry in &reg.projects {
        let cfg_file = config::config_path(&entry.path);
        if cfg_file.is_file() {
            match config::load_from_path(&cfg_file) {
                Ok(cfg) => println!(
                    "{}  {}  [{}]",
                    entry.name,
                    entry.path.display(),
                    cfg.active_env
                ),
                Err(_) => println!("{}  {}  [invalid ctx.toml]", entry.name, entry.path.display()),
            }
        } else {
            println!("{}  {}  [missing]", entry.name, entry.path.display());
        }
    }

    Ok(())
}
