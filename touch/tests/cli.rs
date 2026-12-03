// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use assert_cmd::Command;
use predicates::prelude::predicate;
use std::fs::{OpenOptions, read_to_string};
use tempfile::tempdir;

#[test]
fn test_touch_cli_success() {
    let dir = tempdir().unwrap();
    let mut cmd = Command::cargo_bin("touch").unwrap();

    let file_path = dir.path().join("test_file");
    cmd.arg(file_path.to_string_lossy().to_string())
        .assert()
        .success()
        .stdout(predicate::str::is_empty());

    assert!(file_path.is_file());

    let data = read_to_string(file_path).unwrap();
    assert_eq!(data, "");
}

#[test]
fn test_touch_cli_size_success() {
    let dir = tempdir().unwrap();
    let mut cmd = Command::cargo_bin("touch").unwrap();

    let file_path = dir.path().join("test_file");
    cmd.arg(file_path.to_string_lossy().to_string())
        .arg("2m")
        .assert()
        .success()
        .stdout(predicate::str::is_empty());

    assert!(file_path.is_file());

    let data = read_to_string(&file_path).unwrap();
    assert_ne!(data, "");

    let len = OpenOptions::new()
        .read(true)
        .open(file_path)
        .unwrap()
        .metadata()
        .unwrap()
        .len();
    assert_eq!(len, 2 * 1024 * 1024);
}

#[test]
fn test_touch_cli_version() {
    let mut cmd = Command::cargo_bin("touch").unwrap();
    cmd.arg("-V")
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"^touch \d+\.\d+\.\d+").unwrap());
}
