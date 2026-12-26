use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Commands, SeedTaxonomyArgs};

mod cli;

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::SeedTaxonomy(seed_args) => seed_taxonomy(cli.debug, seed_args),
    }
}

fn seed_taxonomy(debug: bool, seed_args: SeedTaxonomyArgs) -> Result<()> {
    println!("TBD");
    println!(
        "debug = {}, unauthenticated = {}, force_refresh = {}, min_popularity = {:?}",
        debug, seed_args.unauthenticated, seed_args.force_refresh, seed_args.min_popularity
    );
    Ok(())
}
