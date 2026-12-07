use std::env;

use anyhow::{Result, bail};

use flags::count_lines_in_file;

fn main() -> Result<()> {
    let mut word_mode = "lines";
    let paths: Vec<_> = env::args().skip(1).collect();
    if paths.is_empty() {
        bail!("Usage: count [-w] <FILE>")
    }
    for path in paths {
        if &path == "-w" {
            word_mode = "words";
            continue;
        }
        let count = count_lines_in_file(&path)?;
        match word_mode {
            "words" => println!("{}: {} words", path, count.words),
            "lines" => println!("{}: {} lines", path, count.lines),
            _ => bail!("{word_mode} flag not recognised"),
        }
    }
    Ok(())
}
