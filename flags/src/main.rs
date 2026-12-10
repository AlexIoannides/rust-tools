use anyhow::{Result, bail};
use clap::Parser;

use flags::count_lines_in_file;

enum CountMode {
    Words,
    Lines,
}

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    words: bool,
    #[arg(required = true)]
    files: Vec<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let count_mode = if args.words {
        CountMode::Words
    } else {
        CountMode::Lines
    };
    let paths: Vec<_> = args.files;
    if paths.is_empty() {
        bail!("Usage: count [-w] <FILE>")
    }
    for path in paths {
        let count = count_lines_in_file(&path)?;
        match count_mode {
            CountMode::Words => println!("{}: {} words", path, count.words),
            CountMode::Lines => println!("{}: {} lines", path, count.lines),
        }
    }
    Ok(())
}
