//! Command line interface for logbook

use std::{env, fs, io::Write};

use anyhow::Result;

use logbook;

const LOGBOOK_FILENAME: &str = "logbook.txt";

fn main() -> Result<()> {
    // Get message to add to log
    let args: Vec<_> = env::args().skip(1).collect();
    // Read log
    if args.is_empty() {
        if let Some(log) = logbook::read(LOGBOOK_FILENAME)? {
            println!("{log}");
        } else {
            println!("Logbook is empty.")
        }
    } else {
        // Write to log
        let file = fs::File::options()
            .create(true)
            .append(true)
            .open(LOGBOOK_FILENAME)?;
        let msg = args.join("\n");
        writeln!(&file, "{msg}")?;
    }

    // Exit
    Ok(())
}
