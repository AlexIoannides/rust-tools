use std::env;

use anyhow::{Context, Result};

use args::count_lines_in_file;

fn main() -> Result<()> {
    let path = env::args().nth(1).context("USAGE: count <FILE>")?;
    let n_lines = count_lines_in_file(&path)?;
    println!("{n_lines} lines");
    Ok(())
}
