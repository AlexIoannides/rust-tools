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

pub fn append(path: &str, msg: &str) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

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

    #[test]
    fn append_creates_file_if_necessary() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("new_log.txt").into_string().unwrap();
        let msg = String::from("foo");
        append(&path, &msg).unwrap();
        assert!(fs::exists(&path).unwrap(), "file does not exist");
        assert_eq!(fs::read_to_string(&path).unwrap(), msg, "wrong text");
    }
}
