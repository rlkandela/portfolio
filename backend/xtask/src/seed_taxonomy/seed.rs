use anyhow::{Context, Result};

use crate::{
    cli::SeedTaxonomyArgs,
    seed_taxonomy::{
        cache::{Cache, FsCache, WriteOnlyCache},
        stack_exchange::{StackExchangeClient, UreqClient},
    },
};

const CARGO_MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");

fn get_app_key() -> Option<String> {
    std::env::var("SE_APP_KEY").ok().filter(|k| !k.is_empty())
}

pub fn seed_taxonomy(seed_args: SeedTaxonomyArgs) -> Result<()> {
    let manifest_dir = std::path::Path::new(CARGO_MANIFEST_DIR);
    let cache_dir = manifest_dir
        .parent()
        .with_context(|| format!("`CARGO_MANIFEST_DIR` ({:?}) has no parent.", manifest_dir))?
        .join("target/xtask-cache/stack_exchange");
    let fs_cache = FsCache::new(cache_dir).context("While creating FsCache")?;
    let cache: Box<dyn Cache> = if seed_args.force_refresh {
        Box::new(WriteOnlyCache::wrap(fs_cache))
    } else {
        Box::new(fs_cache)
    };
    let mut app_key = get_app_key();
    if app_key.is_none() {
        eprintln!("No SE_APP_KEY found"); // TODO // Replace with proper logging
    }
    if seed_args.unauthenticated {
        app_key = None;
        eprintln!("Ignoring SE_APP_KEY if present"); // TODO // Replace with proper logging
    }
    let http_client = UreqClient::new();
    let client = StackExchangeClient::new(http_client, cache, app_key)
        .context("While obtaining a new Stack Exchange Client")?;
    let response = client.get_tags(seed_args.min_popularity)?;
    let tag = &response[0];
    println!("tag: {:?}", tag);
    let synonyms_response = client.get_tag_synonyms()?;
    println!("synonyms: {}", synonyms_response.len());
    synonyms_response
        .iter()
        .take(30)
        .enumerate()
        .for_each(|(idx, val)| println!("synonym[{}]: {}", idx, val.from_tag));
    Ok(())
}
