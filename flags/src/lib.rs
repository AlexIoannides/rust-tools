//! Utilities for counting lines and whitespace-separated words in text.

use std::fs::File;
use std::io::{BufRead, BufReader};

use anyhow::{Context as _, Result};

/// Counts for a text input.
#[derive(Default)]
pub struct Count {
    /// Number of lines.
    pub lines: usize,
    /// Number of whitespace-separated words.
    pub words: usize,
}

/// Counts the lines and whitespace-separated words in a file.
///
/// # Errors
///
/// Returns an error if the file cannot be opened or read.
pub fn count_lines_in_file(path: &String) -> Result<Count> {
    let file = File::open(path).with_context(|| path.clone())?;
    count_lines_and_words(BufReader::new(file)).with_context(|| path.clone())
}

/// Counts the lines and whitespace-separated words in a readable input.
///
/// # Errors
///
/// Returns an error if reading a line fails.
pub fn count_lines_and_words<T: BufRead>(input: T) -> Result<Count> {
    let mut counts = Count::default();
    for line in input.lines() {
        counts.words += line?.split_whitespace().count();
        counts.lines += 1;
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor, Error, Read, Result};

    use super::*;

    #[test]
    fn count_lines_returns_expected_line_count() {
        let input = Cursor::new("The cat sat\non the mat.");
        let actual_count = count_lines_and_words(input).unwrap();
        let expect_lc = 2;
        assert_eq!(
            actual_count.lines, expect_lc,
            "wrong lin1e count - expected {}, got {}",
            expect_lc, actual_count.lines
        );
    }

    #[test]
    fn count_lines_returns_expected_word_count() {
        let input = Cursor::new("The cat sat\non the mat.");
        let actual_count = count_lines_and_words(input).unwrap();
        let expect_wc = 6;
        assert_eq!(
            actual_count.words, expect_wc,
            "wrong word count - expected {}, got {}",
            expect_wc, actual_count.words
        );
    }

    struct ErrorReader;

    impl Read for ErrorReader {
        fn read(&mut self, _buf: &mut [u8]) -> Result<usize> {
            Err(Error::other("oh no"))
        }
    }

    #[test]
    fn count_lines_handles_io_errors() {
        let input = BufReader::new(ErrorReader);
        let lc = count_lines_and_words(input);
        assert!(lc.is_err(), "no error returned")
    }
}
