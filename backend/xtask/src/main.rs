use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Commands};

mod cli;
mod seed_taxonomy;

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::SeedTaxonomy(seed_args) => seed_taxonomy::seed_taxonomy(seed_args),
    }
}
