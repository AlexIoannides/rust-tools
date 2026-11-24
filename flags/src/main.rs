// TODO

use std::io::stdin;

use flags::count_words;

fn main() {
    let wc = count_words(stdin().lock());
    match wc {
        Ok(n) => println!("{n} words"),
        Err(msg) => println!("ERROR: {msg}"),
    }
}
