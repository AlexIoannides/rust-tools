//! Logbook API

use std::fs;

use anyhow::Result;

pub fn read(path: &str) -> Result<Option<String>> {
    if fs::exists(path)? {
        let log = fs::read_to_string(path)?;
        if log.is_empty() {
            Ok(None)
        } else {
            Ok(Some(log))
        }
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_returns_none_if_file_does_not_exist() {
        let text = read("does/not/exist.txt").unwrap();
        assert_eq!(text, None, "expected None");
    }

    #[test]
    fn read_returns_none_for_empty_file() {
        let text = read("tests/data/empty.txt").unwrap();
        assert_eq!(text, None, "expected None");
    }

    #[test]
    fn read_returns_contents_of_file_as_string() {
        let text = read("tests/data/logbook.txt").unwrap().unwrap();
        assert_eq!(text.trim_end(), String::from("hello world"), "wrong text");
    }
}
