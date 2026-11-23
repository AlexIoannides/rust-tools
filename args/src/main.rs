use std::env;

use anyhow::{Result, bail};

use args::count_lines_in_file;

fn main() -> Result<()> {
    let paths: Vec<_> = env::args().skip(1).collect();
    if paths.is_empty() {
        bail!("USAGE: count <FILE>")
    }
    for path in paths {
        let n_lines = count_lines_in_file(&path)?;
        println!("{path}: {n_lines} lines");
    }
    Ok(())
}
