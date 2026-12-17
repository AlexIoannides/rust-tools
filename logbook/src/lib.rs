//! Logbook API

use std::path::Path;
use std::{fs, io::Write};

use anyhow::Result;

pub fn read(path: impl AsRef<Path>) -> Result<Option<String>> {
    if fs::exists(&path)? {
        let log = fs::read_to_string(&path)?;
        if log.is_empty() {
            Ok(None)
        } else {
            Ok(Some(log))
        }
    } else {
        Ok(None)
    }
}

pub fn append(path: impl AsRef<Path>, msg: &str) -> Result<()> {
    let file = fs::File::options()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(&file, "{msg}")?;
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
        let path = dir.path().join("new_log.txt");
        let msg = String::from("foo");
        append(&path, &msg).unwrap();
        assert_eq!(fs::read_to_string(path).unwrap().trim_end(), msg, "wrong text");
    }
}
