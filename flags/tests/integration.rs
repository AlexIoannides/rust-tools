// Integration tests.
use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;

#[test]
fn binary_with_no_args_prints_usage() {
    cargo_bin_cmd!("flags")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
}

#[test]
fn binary_counts_lines_in_names_file() {
    cargo_bin_cmd!("flags")
        .arg("tests/data/test_file.txt")
        .assert()
        .success()
        .stdout(predicate::str::contains("2 lines"));
}

#[test]
fn binary_counts_words_in_names_file() {
    cargo_bin_cmd!("flags")
        .arg("tests/data/test_file.txt")
        .assert()
        .success()
        .stdout(predicate::str::contains("5 words"));
}
