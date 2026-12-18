mod commands;
mod config;
mod secrets;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "ctx",
    version,
    about = "Local developer context & environment manager"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Initialize a ctx.toml file in the current directory
    Init {
        /// Optional project name (defaults to current folder name)
        #[arg(long)]
        name: Option<String>,
    },
    /// Switch the active environment
    Use {
        /// Target environment name (e.g. dev, staging, prod)
        env: String,
    },
    /// Set a configuration value or secret for the active environment
    Set {
        key: String,
        value: String,
        /// Store the value in the OS Keychain instead of ctx.toml
        #[arg(long)]
        secret: bool,
    },
    /// Get a configuration value or secret for the active environment
    Get {
        key: String,
        /// Retrieve the value from the OS Keychain
        #[arg(long)]
        secret: bool,
    },
    /// Show the current project, active environment, settings, and secret keys
    Status,
    /// Export the active project context
    Export {
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { name } => commands::init::run(name),
        Commands::Use { env } => commands::env_use::run(env),
        Commands::Set { key, value, secret } => commands::config_cmd::run_set(key, value, secret),
        Commands::Get { key, secret } => commands::config_cmd::run_get(key, secret),
        Commands::Status => commands::status::run(),
        Commands::Export { json } => commands::export::run(json),
    }
}
