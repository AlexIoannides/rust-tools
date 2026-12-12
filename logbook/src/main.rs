//! Command line interface for logbook

use std::{env, fs::File, io::Write};

use ::anyhow::{bail, Result};

const LOGBOOK_FILENAME: &str = "logbook.txt";

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() {
        bail!("Usage: logbook <MESSAGE>");
    }
    let file = File::options().create(true).append(true).open(LOGBOOK_FILENAME)?;
    let msg = args.join(" ");
    writeln!(&file, "{msg}")?;
    Ok(())
}
