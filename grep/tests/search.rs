// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use anyhow::{Result, bail};
use assert_cmd::Command;
use colored::control::{set_override, unset_override};
use grep::{
    Color, MatchSpan, SearchConfig, default_jobs, find_matches, format_line_match, run_on_reader,
    validate_pattern,
};
use predicates::{boolean::PredicateBooleanExt, prelude::predicate};
use std::{
    fs::File,
    io::{BufReader, Cursor, Write, sink, stdin},
};
use tempfile::{NamedTempFile, tempdir};

#[test]
fn test_grep_cli_matches_in_file() {
    let mut tmp = NamedTempFile::new().unwrap();
    writeln!(tmp, "first line").unwrap();
    writeln!(tmp, "target needle here").unwrap();

    let mut cmd = Command::cargo_bin("grep").unwrap();
    cmd.arg("needle")
        .arg(tmp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("target needle here"));
}

#[test]
fn test_grep_cli_reads_from_stdin() {
    let mut cmd = Command::cargo_bin("grep").unwrap();
    cmd.arg("needle")
        .write_stdin("alpha\nbeta needle gamma\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("beta needle gamma"))
        .stdout(predicate::str::contains("alpha").not());
}

#[test]
fn test_grep_cli_fails_on_empty_pattern() {
    let mut cmd = Command::cargo_bin("grep").unwrap();
    cmd.arg("")
        .assert()
        .failure()
        .stderr(predicate::str::contains("pattern cannot be empty"));
}

#[test]
fn test_grep_default_jobs_is_at_least_one() {
    assert!(default_jobs() >= 1);
}

#[test]
fn test_grep_validate_pattern_rejects_empty_and_allows_whitespace() {
    assert!(validate_pattern("").is_err());
    assert!(validate_pattern(" ").is_ok());
    assert!(validate_pattern("\t").is_ok());
    assert!(validate_pattern("needle").is_ok());
}

#[test]
fn test_grep_find_matches_case_sensitive_and_insensitive() {
    let sensitive = find_matches("foo Foo foo", "foo", true);
    assert_eq!(
        sensitive,
        vec![
            MatchSpan { start: 0, end: 3 },
            MatchSpan { start: 8, end: 11 },
        ]
    );

    let insensitive = find_matches("Foo BAR foo", "foo", false);
    assert_eq!(
        insensitive,
        vec![
            MatchSpan { start: 0, end: 3 },
            MatchSpan { start: 8, end: 11 },
        ]
    );
}

#[test]
fn test_grep_find_matches_is_non_overlapping_and_handles_empty_inputs() {
    let spans = find_matches("aaaa", "aa", true);
    assert_eq!(
        spans,
        vec![
            MatchSpan { start: 0, end: 2 },
            MatchSpan { start: 2, end: 4 },
        ]
    );

    assert_eq!(find_matches("", "foo", false), [] as [MatchSpan; 0]);
    assert_eq!(find_matches("foo", "", false), [] as [MatchSpan; 0]);
}

#[test]
fn test_grep_find_matches_unicode_preserves_char_boundaries() {
    let line = "prefix İstanbul suffix";
    let needle_lower = format!("{}stanbul", 'İ'.to_lowercase());
    let spans = find_matches(line, &needle_lower, false);
    assert_eq!(spans.len(), 1);
    assert_eq!(&line[spans[0].start..spans[0].end], "İstanbul");
}

#[test]
fn test_grep_format_line_match_includes_optional_line_number() {
    set_override(true);

    let line = "hello world";
    let spans = [MatchSpan { start: 6, end: 11 }];

    let without_num = format_line_match(3, line, spans, Color::Blue, false);
    assert!(without_num.contains("world"));
    assert!(!without_num.contains("3:  "));

    let with_num = format_line_match(3, line, spans, Color::Blue, true);
    assert!(with_num.contains("3:"));
    assert!(with_num.contains("world"));

    unset_override();
}

#[test]
fn test_grep_run_on_reader_and_file() {
    let input = Cursor::new(b"first line\nsecond needle line\nthird line\n");
    let reader_cfg = SearchConfig::new("needle").line_numbers(true);
    let mut output = Vec::new();
    run_on_reader(input, &reader_cfg, &mut output).unwrap();

    let rendered = String::from_utf8(output).unwrap();
    assert!(rendered.contains("2:"));
    assert!(rendered.contains("second "));
    assert!(rendered.contains("needle"));
    assert!(rendered.contains(" line"));
    assert!(!rendered.contains("first line"));

    let mut tmp = NamedTempFile::new().unwrap();
    writeln!(tmp, "alpha").unwrap();
    writeln!(tmp, "beta needle gamma").unwrap();

    let file_cfg = SearchConfig::new("NEEDLE").path(tmp.path());
    let mut file_out = Vec::new();
    run(&file_cfg, &mut file_out).unwrap();
}

#[test]
fn test_grep_run_errors_on_empty_pattern_and_directory_path() {
    let empty_cfg = SearchConfig::new("");
    assert!(run(&empty_cfg, sink()).is_err());

    let temp_dir = tempdir().unwrap();
    let dir_cfg = SearchConfig::new("needle").path(temp_dir.path());
    assert!(run(&dir_cfg, sink()).is_err());
}

fn run<W>(config: &SearchConfig, mut writer: W) -> Result<()>
where
    W: Write,
{
    validate_pattern(config.pattern())?;

    if let Some(path) = config.file_path() {
        if !path.is_file() {
            bail!("`{}` is not a regular file", path.display());
        }

        let file = File::open(path)?;
        run_on_reader(BufReader::new(file), config, &mut writer)?;
    } else {
        let stdin = stdin();
        run_on_reader(stdin.lock(), config, &mut writer)?;
    }

    Ok(())
}
