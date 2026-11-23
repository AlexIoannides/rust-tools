//! Utilities for counting lines in files.
//!
//! Provides an extension of ```rust-tools/count/lib.rs::count_lines```.

use std::{fs, io};

use anyhow::Result;

use count::count_lines;

pub fn count_lines_in_file(path: &String) -> Result<usize> {
    let file = fs::File::open(path)?;
    let line_count = count_lines(io::BufReader::new(file))?;
    Ok(line_count)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn count_lines_in_file_returns_expected_line_count() {
        let test_file_path = "src/test_file.txt".to_string();
        let actual_lc = count_lines_in_file(&test_file_path).unwrap();
        let expect_lc = 5;
        assert_eq!(
            actual_lc, expect_lc,
            "wrong line count - expected {expect_lc}, got {actual_lc}"
        );
    }

    #[test]
    fn count_lines_handles_io_errors() {
        let test_file_path_not_exist: String = "NOT_A_FILE.txt".to_string();
        assert!(
            count_lines_in_file(&test_file_path_not_exist).is_err(),
            "no error returned for path to file that doesn't exist"
        );

        let test_file_path_is_dir: String = "src".to_string();
        assert!(
            count_lines_in_file(&test_file_path_is_dir).is_err(),
            "no error returned when file path points to directory"
        );
    }
}
