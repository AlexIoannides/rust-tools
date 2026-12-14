//! Command line interface for logbook

use std::{
    env,
    fs,
    io::Write,
};

use ::anyhow::Result;

const LOGBOOK_FILENAME: &str = "logbook.txt";

fn main() -> Result<()> {
    // Get message to add to log
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() {
        match fs::exists(LOGBOOK_FILENAME) {
            Ok(true) => {
                // Print current state of log
                let log = fs::read_to_string(LOGBOOK_FILENAME)?;
                print!("{log}");
            },
            Ok(false) => println!("Logbook is empty."),
            Err(_) => println!("Cannot access FS."),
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
