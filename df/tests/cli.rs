use assert_cmd::Command;
use predicates::{boolean::PredicateBooleanExt, prelude::predicate};

#[test]
fn test_df_cli_success() {
    let mut cmd = Command::cargo_bin("df").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::is_empty().not());
}

#[test]
fn test_df_cli_version() {
    let mut cmd = Command::cargo_bin("df").unwrap();
    cmd.arg("-V")
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"^df \d+\.\d+\.\d+").unwrap());
}
