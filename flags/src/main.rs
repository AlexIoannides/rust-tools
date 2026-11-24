// TODO

use std::io::stdin;

use flags::{Count, count_lines_and_words};

fn main() {
    let count = count_lines_and_words(stdin().lock());
    match count {
        Ok(Count {
            lines: lc,
            words: wc,
        }) => println!("{lc} lines and {wc} words"),
        Err(msg) => println!("ERROR: {msg}"),
    }
}
