use std::io::{BufRead, Result};

pub fn count_words<T: BufRead>(_input: T) -> Result<usize> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor};

    use super::*;

    #[test]
    fn count_lines_returns_expected_line_count() {
        let input = Cursor::new("The cat sat\non the mat.");
        let actual_wc = count_words(input).unwrap();
        let expect_wc = 6;
        assert_eq!(
            actual_wc, expect_wc,
            "wrong word count - expected {expect_wc}, got {actual_wc}"
        );
    }
}
