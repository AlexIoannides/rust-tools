use std::env;

use anyhow::{Result, bail};

use flags::count_lines_in_file;

fn main() -> Result<()> {
    let paths: Vec<_> = env::args().skip(1).collect();
    if paths.is_empty() {
        bail!("USAGE: count <FILE>")
    }
    for path in paths {
        let count = count_lines_in_file(&path)?;
        println!("{}: {} lines", path, count.lines);
        println!("{}: {} words", path, count.words);
    }
    Ok(())
}
