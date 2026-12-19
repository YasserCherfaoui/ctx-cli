use anyhow::{Context, Result};
use std::env;

use crate::config::{self, Config};

pub fn format_list(cfg: &Config) -> String {
    cfg.envs
        .keys()
        .map(|name| {
            if name == &cfg.active_env {
                format!("* {name}")
            } else {
                format!("  {name}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn run() -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;
    println!("{}", format_list(&cfg));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_marks_active_environment() {
        let mut cfg = Config::new("demo".to_string());
        cfg.switch_env("staging");
        cfg.switch_env("prod");
        cfg.switch_env("dev");

        let out = format_list(&cfg);
        assert_eq!(out, "* dev\n  prod\n  staging");
    }
}
