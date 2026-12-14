//! Logbook API

pub fn read(path: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_returns_none_if_file_does_not_exist() {
        let text = read("does/not.exist.txt");
        assert_eq!(text, None);
    }
}
