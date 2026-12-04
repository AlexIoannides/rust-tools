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
    let arg1 = "tests/data/test_file_1.txt";
    let arg2 = "tests/data/test_file_2.txt";
    let expected_stdout_1 = format!("{arg1}: 2 lines");
    let expected_stdout_2 = format!("{arg2}: 3 lines");
    cargo_bin_cmd!("flags")
        .arg(arg1)
        .arg(arg2)
        .assert()
        .success()
        .stdout(predicate::str::contains(expected_stdout_1))
        .stdout(predicate::str::contains(expected_stdout_2));
}

#[test]
fn binary_counts_words_in_names_file() {
    let arg1 = "tests/data/test_file_1.txt";
    let arg2 = "tests/data/test_file_2.txt";
    let expected_stdout_1 = format!("{arg1}: 5 words");
    let expected_stdout_2 = format!("{arg2}: 6 words");
    cargo_bin_cmd!("flags")
        .arg(arg1)
        .arg(arg2)
        .assert()
        .success()
        .stdout(predicate::str::contains(expected_stdout_1))
        .stdout(predicate::str::contains(expected_stdout_2));}
