// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use assert_cmd::Command;
use predicates::{boolean::PredicateBooleanExt, prelude::predicate};

#[test]
fn test_lsusb_cli_success() {
    let mut cmd = Command::cargo_bin("lsusb").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::is_empty().not());
}

#[test]
fn test_lsusb_cli_version() {
    let mut cmd = Command::cargo_bin("lsusb").unwrap();
    cmd.arg("-V")
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"^lsusb \d+\.\d+\.\d+").unwrap());
}
