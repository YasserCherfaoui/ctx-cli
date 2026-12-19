use anyhow::{Context, Result};
use std::env;

use crate::config;
use crate::registry;

pub fn run(name: Option<String>) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, path) = config::init_at(&cwd, name)?;
    registry::register_project(&cfg.project, &cwd)?;

    println!("Initialized project \"{}\"", cfg.project);
    println!("Config: {}", path.display());
    println!("Active environment: {}", cfg.active_env);
    Ok(())
}
