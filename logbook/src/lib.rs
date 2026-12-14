//! Logbook API

use anyhow::Result;

pub fn read(path: &str) -> Result<Option<String>> {
    Ok(None)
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
        let text = read("tests/data/empty.txt").unwrap();
        assert_eq!(text, Some(String::from("hello world")), "wrong text");
    }
}
