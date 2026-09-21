use std::process::{Command, Output};

fn semcmp(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_semcmp"))
        .args(args)
        .output()
        .expect("semcmp should run")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_string()
}

#[test]
fn prints_greater_version() {
    let output = semcmp(&["1.2.3", "1.10.0"]);

    assert!(output.status.success());
    assert_eq!(stdout(&output), "1.10.0");
}

#[test]
fn prints_equal_for_build_metadata_only_difference() {
    let output = semcmp(&["1.2.3+001", "1.2.3+999"]);

    assert!(output.status.success());
    assert_eq!(stdout(&output), "equal");
}

#[test]
fn compares_prerelease_identifiers() {
    let output = semcmp(&["1.0.0-alpha.10", "1.0.0-alpha.2"]);

    assert!(output.status.success());
    assert_eq!(stdout(&output), "1.0.0-alpha.10");
}

#[test]
fn rejects_missing_argument() {
    let output = semcmp(&["1.2.3"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("usage: semcmp"));
}

#[test]
fn rejects_leading_zeroes() {
    let output = semcmp(&["01.2.3", "1.2.3"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("invalid left version"));
}
