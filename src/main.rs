mod commands;
mod config;
mod registry;
mod secrets;

use anyhow::Result;
use clap::{Parser, Subcommand};

use commands::export::ExportFormat;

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
    /// List all configured environments and mark the active one
    List,
    /// List globally registered ctx projects
    Projects {
        /// Remove entries whose directory or ctx.toml no longer exists
        #[arg(long)]
        prune: bool,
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
    /// Remove a configuration value or secret from the active environment
    Unset {
        key: String,
        /// Delete the secret from the OS Keychain and remove it from secret_keys
        #[arg(long)]
        secret: bool,
    },
    /// Show the current project, active environment, settings, and secret keys
    Status,
    /// Validate required_keys and required_secrets for the active environment
    Check,
    /// Run a command with active settings and OS Keychain secrets injected into its environment
    Run {
        /// Command and arguments to execute (precede with `--`)
        #[arg(trailing_var_arg = true, required = true)]
        command: Vec<String>,
    },
    /// Export the active project context
    Export {
        /// Output as JSON (shorthand for `--format json`)
        #[arg(long)]
        json: bool,
        /// Output format (`json` or `env`)
        #[arg(long, value_enum)]
        format: Option<ExportFormat>,
        /// Include OS Keychain secret values (only valid with `--format env`)
        #[arg(long)]
        include_secrets: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { name } => commands::init::run(name),
        Commands::Use { env } => commands::env_use::run(env),
        Commands::List => commands::list::run(),
        Commands::Projects { prune } => commands::projects::run(prune),
        Commands::Set { key, value, secret } => commands::config_cmd::run_set(key, value, secret),
        Commands::Get { key, secret } => commands::config_cmd::run_get(key, secret),
        Commands::Unset { key, secret } => commands::config_cmd::run_unset(key, secret),
        Commands::Status => commands::status::run(),
        Commands::Check => commands::check::run(),
        Commands::Run { command } => commands::run_cmd::run(command),
        Commands::Export {
            json,
            format,
            include_secrets,
        } => commands::export::run(json, format, include_secrets),
    }
}
