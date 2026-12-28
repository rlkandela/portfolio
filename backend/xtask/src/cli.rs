use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// Cli for executing utility commands for the backend project.
#[derive(Parser)]
#[command(name = "Portfolio Backend XTask", version)]
pub struct Cli {
    // TODO // Use this in the logging setup or replace with --log-level
    /// Enables debug logging.
    #[arg(long, global = true)]
    pub debug: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Seeds the taxonomy from Stack Exchange + sqlite.
    SeedTaxonomy(SeedTaxonomyArgs),
}

#[derive(Args)]
pub struct SeedTaxonomyArgs {
    /// Setting this causes the requests to Stack Exchange to be unauthenticated.
    #[arg(long)]
    pub unauthenticated: bool,

    /// Forces the seeding by invalidating the cache.
    #[arg(long)]
    pub force_refresh: bool,

    /// Minimum number of Stack Overflow questions for a tag to be included.
    /// Setting this to 0 retrieves all the tags.
    #[arg(long, default_value_t = 100)]
    pub min_popularity: usize,

    /// Route to SQLite DB.
    pub sqlite_db: PathBuf,
}
