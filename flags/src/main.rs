use std::env;

use anyhow::{Result, bail};

use flags::count_lines_in_file;

enum CountMode {
    Words,
    Lines,
}

fn main() -> Result<()> {
    let mut count_mode = CountMode::Lines;
    let paths: Vec<_> = env::args().skip(1).collect();
    if paths.is_empty() {
        bail!("Usage: count [-w] <FILE>")
    }
    for path in paths {
        if &path == "-w" {
            count_mode = CountMode::Words;
            continue;
        }
        let count = count_lines_in_file(&path)?;
        match count_mode {
            CountMode::Words => println!("{}: {} words", path, count.words),
            CountMode::Lines => println!("{}: {} lines", path, count.lines),
        }
    }
    Ok(())
}
