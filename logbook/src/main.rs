//! Command line interface for logbook

use std::{
    env,
    fs::{File, read_to_string},
    io::Write,
};

use ::anyhow::{Result, bail};

const LOGBOOK_FILENAME: &str = "logbook.txt";

fn main() -> Result<()> {
    // Get message to add to log
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() {
        bail!("Usage: logbook <MESSAGE>");
    }

    // Write to log
    let file = File::options()
        .create(true)
        .append(true)
        .open(LOGBOOK_FILENAME)?;
    let msg = args.join("\n");
    writeln!(&file, "{msg}")?;

    // Print current state of log
    let log = read_to_string(LOGBOOK_FILENAME)?;
    print!("{log}");

    // Exit
    Ok(())
}
