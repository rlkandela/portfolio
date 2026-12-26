use anyhow::{Result, bail};

fn main() -> Result<()> {
    let task = std::env::args().nth(1);

    match task.as_deref() {
        Some("seed-taxonomy") => seed_taxonomy(),
        _ => bail!("usage: cargo xtask seed-taxonomy"),
    }
}

fn seed_taxonomy() -> Result<()> {
    println!("TBD");
    Ok(())
}
