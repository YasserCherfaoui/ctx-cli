use anyhow::{bail, Context, Result};
use std::env;

use crate::config;

pub fn run(target_env: String) -> Result<()> {
    let trimmed = target_env.trim();
    if trimmed.is_empty() {
        bail!("Environment name cannot be empty.");
    }

    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (mut cfg, path) = config::load_from_dir(&cwd)?;
    let old_env = cfg.switch_env(trimmed);
    config::save_to_path(&path, &cfg)?;

    println!(
        "Switched \"{}\" environment: {} -> {}",
        cfg.project, old_env, cfg.active_env
    );
    Ok(())
}
