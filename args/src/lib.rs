//! Utilities for counting lines in files.
//!
//! Provides an extension of ```rust-tools/count/lib.rs::count_lines```.

use std::{fs, io};

use anyhow::{Context, Result};

use count::count_lines;

/// Counts the lines in the file at `path`.
///
/// Opens `path` as a buffered file and delegates line counting to [`count_lines`].
///
/// # Errors
///
/// Returns an error if the file cannot be opened or if reading its contents fails.
/// The error context includes the supplied file path.
///
/// # Examples
///
/// ```
/// use args::count_lines_in_file;
///
/// let line_count = count_lines_in_file(&"src/test_data/test_file.txt".to_string())?;
/// assert_eq!(line_count, 5);
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn count_lines_in_file(path: &String) -> Result<usize> {
    let file = fs::File::open(path).with_context(|| path.clone())?;
    count_lines(io::BufReader::new(file)).with_context(|| path.clone())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn count_lines_in_file_returns_expected_line_count() {
        let test_file_path = "src/test_data/test_file.txt".to_string();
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
        let line_count = count_lines_in_file(&test_file_path_not_exist);
        assert!(
            line_count.is_err(),
            "no error returned for path to file that doesn't exist"
        );
        assert_eq!(
            line_count.unwrap_err().to_string(),
            test_file_path_not_exist,
            "invalid error message"
        );

        let test_file_path_is_dir: String = "src".to_string();
        let line_count = count_lines_in_file(&test_file_path_is_dir);
        assert!(
            line_count.is_err(),
            "no error returned when file path points to directory"
        );
        assert_eq!(
            line_count.unwrap_err().to_string(),
            test_file_path_is_dir,
            "invalid error message"
        );
    }
}
