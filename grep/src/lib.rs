// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

#![warn(missing_docs)]

//! # grep
//!
//! A Rust implementation of `grep`, built for Windows first but cross-platform in theory.
//!
//! ## MSRV
//!
//! | Version | Edition | MSRV |
//! | --- | --- | --- |
//! | `<= 0.1.0` | 2024 | 1.85.0 |
//!
//! ## Features
//!
//! - [x] Basic search (case-insensitive by default)
//! - [x] Case-sensitive search
//! - [x] Line numbers
//! - [ ] Count (`-c`)
//! - [ ] Regex
//! - [ ] Glob
//!
//! ## Usage Example
//!
//! To look for `needle` in a file or stdin:
//!
//! ```rust,no_run
//! use grep::{SearchConfig, default_jobs, run_on_reader, validate_pattern};
//! use std::{
//!     fs::OpenOptions,
//!     io::{BufReader, BufWriter, Write},
//!     path::PathBuf,
//! };
//!
//! let pattern = "needle";
//! let path: Option<PathBuf> = Some("path/to/file".into()); // or None to use stdin
//! let color_str = "blue"; // or hexcode like #ff4500
//! let jobs = default_jobs(); // returns 75% of available cores
//!
//! validate_pattern(pattern).unwrap();
//!
//! let mut config = SearchConfig::new(pattern)
//!     .color(color_str)
//!     .jobs(jobs)
//!     .case_sensitive(false)
//!     .line_numbers(true);
//! let stdout = std::io::stdout();
//! let mut out = BufWriter::new(stdout.lock());
//!
//! if let Some(path) = path {
//!     assert!(path.is_file(), "not a file: {}", path.display());
//!
//!     config = config.path(&path);
//!     let file = OpenOptions::new().read(true).open(&path).unwrap();
//!     run_on_reader(BufReader::new(file), &config, &mut out).unwrap();
//! } else {
//!     let stdin = std::io::stdin();
//!     run_on_reader(stdin.lock(), &config, &mut out).unwrap();
//! }
//!
//! out.flush().unwrap();
//! ```
//!
//! ## Benchmarks
//!
//! ```text
//! Timer precision: 100 ns
//! grep                  fastest       │ slowest       │ median        │ mean          │ samples │ iters
//! ├─ default_jobs       368.5 ns      │ 424.7 ns      │ 371.6 ns      │ 371.4 ns      │ 100     │ 3200
//! ├─ find_matches       103.6 ns      │ 216.1 ns      │ 106 ns        │ 108.4 ns      │ 100     │ 12800
//! ├─ format_line_match  1.499 µs      │ 18.69 µs      │ 1.599 µs      │ 1.765 µs      │ 100     │ 100
//! ├─ run_on_reader      2.074 µs      │ 3.387 µs      │ 2.087 µs      │ 2.114 µs      │ 100     │ 800
//! ╰─ validate_pattern   0.236 ns      │ 0.587 ns      │ 0.239 ns      │ 0.258 ns      │ 100     │ 3276800
//! ```
//!
//! ## Audits
//!
//! | Auditor | Audit Date | Version | Vulnerabilities |
//! | --- | --- | --- | --- |
//! | [cargo-audit](https://crates.io/crates/cargo-audit) | 2026-12-16 | 0.1.0 | 0 |
//!
//! ## License
//!
//! This project is licensed under the [Mozilla Public License, version 2.0](https://www.mozilla.org/en-US/MPL/2.0/).

mod error;

pub use crate::error::{Error, ErrorKind};
pub use colored::Color;

use crate::error::Result;
use colored::Colorize;
use std::{
    io::{BufRead, Write},
    num::NonZero,
    path::{Path, PathBuf},
    thread::available_parallelism,
};

/// Configuration options for searching lines in a file or standard input.
///
/// Use [`SearchConfig::new`] with a non-empty pattern, then chain builder methods to override defaults such as file path, highlight color, thread count, case sensitivity, and line numbers
#[derive(Debug, Clone)]
pub struct SearchConfig {
    pattern: String,
    path: Option<PathBuf>,
    color: Color,
    jobs: usize,
    case_sensitive: bool,
    line_numbers: bool,
}

impl SearchConfig {
    /// Creates a new configuration with `pattern` and default search options.
    ///
    /// ## Arguments
    ///
    /// * `pattern` - Search pattern to match against input lines.
    ///
    /// ## Returns
    ///
    /// A `SearchConfig` with no file path (`stdin`), blue highlights, the default worker thread count, case-insensitive matching, and line numbers disabled
    ///
    /// ## Examples
    ///
    /// ```rust
    /// let config = grep::SearchConfig::new("needle");
    /// ```
    pub fn new<S>(pattern: S) -> Self
    where
        S: Into<String>,
    {
        fn inner(pattern: String) -> SearchConfig {
            SearchConfig {
                pattern,
                path: None,
                color: Color::Blue,
                jobs: default_jobs(),
                case_sensitive: false,
                line_numbers: false,
            }
        }

        inner(pattern.into())
    }

    /// Sets the file path to search instead of reading from standard input
    ///
    /// ## Arguments
    ///
    /// * `path` - Target file path to read lines from
    ///
    /// ## Returns
    ///
    /// The updated configuration with `path` set
    ///
    /// ## Examples
    ///
    /// ```rust,no_run
    /// let config = grep::SearchConfig::new("needle").path("path/to/file");
    /// ```
    #[must_use]
    pub fn path<P>(self, path: P) -> Self
    where
        P: Into<PathBuf>,
    {
        fn inner(mut self_: SearchConfig, path: PathBuf) -> SearchConfig {
            self_.path = Some(path);
            self_
        }

        inner(self, path.into())
    }

    /// Sets the highlight color used for matched spans
    ///
    /// ## Arguments
    ///
    /// * `color` - Highlight color applied to matched text
    ///
    /// ## Returns
    ///
    /// The updated configuration with `color` set
    ///
    /// ## Examples
    ///
    /// ```rust
    /// let config = grep::SearchConfig::new("needle").color(grep::Color::Green);
    /// ```
    #[must_use]
    pub fn color<C>(self, color: C) -> Self
    where
        C: Into<Color>,
    {
        fn inner(mut self_: SearchConfig, color: Color) -> SearchConfig {
            self_.color = color;
            self_
        }

        inner(self, color.into())
    }

    /// Sets the worker thread count, clamped to at least `1`
    ///
    /// ## Arguments
    ///
    /// * `jobs` - Desired number of worker threads
    ///
    /// ## Returns
    ///
    /// The updated configuration with `jobs` clamped to at least `1`
    ///
    /// ## Examples
    ///
    /// ```rust
    /// let config = grep::SearchConfig::new("needle").jobs(4);
    ///
    /// // or
    ///
    /// let config = grep::SearchConfig::new("needle").jobs(grep::default_jobs());
    /// ```
    #[must_use]
    pub fn jobs(mut self, jobs: usize) -> Self {
        self.jobs = jobs.max(1);
        self
    }

    /// Sets whether matching is case-sensitive
    ///
    /// ## Arguments
    ///
    /// * `enabled` - Enables exact case matching when true, or case-insensitive matching when false
    ///
    /// ## Returns
    ///
    /// The updated configuration with `case_sensitive` set
    ///
    /// ## Examples
    ///
    /// ```rust
    /// let config = grep::SearchConfig::new("Needle").case_sensitive(true);
    /// ```
    #[must_use]
    pub fn case_sensitive(mut self, enabled: bool) -> Self {
        self.case_sensitive = enabled;
        self
    }

    /// Sets whether matched lines include a line-number prefix
    ///
    /// ## Arguments
    ///
    /// * `enabled` - Prepends 1-based line numbers when true
    ///
    /// ## Returns
    ///
    /// The updated configuration with `line_numbers` set
    ///
    /// ```rust
    /// let config = grep::SearchConfig::new("needle").line_numbers(true);
    /// ```
    #[must_use]
    pub fn line_numbers(mut self, enabled: bool) -> Self {
        self.line_numbers = enabled;
        self
    }

    /// Returns the configured file path, if any.
    ///
    /// ## Returns
    ///
    /// `Some(&Path)` when a file path is set, or `None` for standard input.
    ///
    /// ## Examples
    ///
    /// ```rust,no_run
    /// let config = grep::SearchConfig::new("needle").path("path/to/file");
    /// if let Some(path) = config.file_path() {
    ///     println!("{}", path.display());
    /// }
    /// ```
    #[must_use]
    pub fn file_path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Returns the configured search pattern as a string slice
    ///
    /// ## Returns
    ///
    /// A reference to the configured search pattern
    ///
    /// ## Examples
    ///
    /// ```rust
    /// let config = grep::SearchConfig::new("needle");
    /// let current = config.pattern();
    /// ```
    #[must_use]
    pub fn pattern(&self) -> &str {
        &self.pattern
    }
}

impl AsRef<SearchConfig> for SearchConfig {
    fn as_ref(&self) -> &SearchConfig {
        self
    }
}

/// A half-open UTF-8 byte range (`start..end`) where a match was found in a line.
///
/// Both `start` and `end` sit on valid UTF-8 character boundaries of the original line, with `start <= end <= line.len()`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchSpan {
    /// Byte offset where the match begins (inclusive)
    pub start: usize,

    /// Byte offset where the match ends (exclusive)
    pub end: usize,
}

/// A matched line along with the byte spans where the pattern appeared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineMatch {
    /// 1-based line number in the input source
    pub line_number: u64,

    /// Line text without trailing newline characters
    pub line: String,

    /// Non-overlapping match ranges within `line`
    pub spans: Vec<MatchSpan>,
}

/// Returns the default worker thread count using 75% of available cores, at least 1
///
/// ## Returns
///
/// Default worker thread count
///
/// ## Examples
///
/// ```rust
/// let jobs = grep::default_jobs();
/// let config = grep::SearchConfig::new("needle").jobs(jobs);
/// ```
pub fn default_jobs() -> usize {
    let cpus = available_parallelism().map_or(1, NonZero::get);
    ((cpus * 3) / 4).max(1)
}

/// Rejects an empty search pattern while allowing whitespace-only patterns
///
/// ## Arguments
///
/// `pattern` - The search pattern
///
/// ## Errors
///
/// Returns an error if `pattern` is empty
///
/// ## Examples
///
/// ```rust
/// grep::validate_pattern("needle").unwrap();
/// // Ok::<(), grep::Error>(())
/// ```
pub fn validate_pattern<S>(pattern: S) -> Result<()>
where
    S: AsRef<str>,
{
    fn inner(pattern: &str) -> Result<()> {
        if pattern.is_empty() {
            return Err(Error::EmptyPattern);
        }
        Ok(())
    }

    inner(pattern.as_ref())
}

/// Returns non-overlapping UTF-8 byte spans where `pattern` matches `line`.
///
/// When `case_sensitive` is false, matching uses lowercase comparison and maps spans back to valid UTF-8 byte boundaries in `line`
///
/// ## Arguments
///
/// `line` - The line to search in
/// `pattern` - The search pattern to look for
/// `case_sensitive` - Whether to do a case-sensitive search
///
/// ## Returns
///
/// A [Vec] of [`MatchSpan`]
///
/// ## Examples
///
/// ```rust
/// let spans = grep::find_matches("Foo bar foo", "foo", false);
/// for span in spans {
///     let matched = &"Foo bar foo"[span.start..span.end];
///     let _ = matched;
/// }
/// ```
pub fn find_matches<S, P>(line: S, pattern: P, case_sensitive: bool) -> Vec<MatchSpan>
where
    S: AsRef<str>,
    P: AsRef<str>,
{
    fn inner(line: &str, pattern: &str, case_sensitive: bool) -> Vec<MatchSpan> {
        if pattern.is_empty() || line.is_empty() {
            return Vec::new();
        }

        if case_sensitive {
            let mut spans = Vec::new();
            let mut search_from = 0;

            while let Some(rel_idx) = line[search_from..].find(pattern) {
                let start = search_from + rel_idx;
                let end = start + pattern.len();

                spans.push(MatchSpan { start, end });
                search_from = end;
            }

            return spans;
        }

        let line_lower = line.to_lowercase();
        let pat_lower = pattern.to_lowercase();

        if pat_lower.is_empty() {
            return Vec::new();
        }

        if line_lower.len() == line.len() && pat_lower.len() == pattern.len() {
            let mut spans = Vec::new();
            let mut search_from = 0;

            while let Some(rel_idx) = line_lower[search_from..].find(&pat_lower) {
                let start = search_from + rel_idx;
                let end = start + pat_lower.len();
                if line.is_char_boundary(start) && line.is_char_boundary(end) {
                    spans.push(MatchSpan { start, end });
                }
                search_from = end;
            }

            return spans;
        }

        find_matches_unicode_fallback(line, &pat_lower)
    }

    inner(line.as_ref(), pattern.as_ref(), case_sensitive)
}

fn find_matches_unicode_fallback(line: &str, pat_lower: &str) -> Vec<MatchSpan> {
    let mut spans = Vec::new();
    let char_starts: Vec<usize> = line.char_indices().map(|(i, _)| i).collect();

    for (start_char_idx, &byte_start) in char_starts.iter().enumerate() {
        let mut candidate = String::new();
        let mut matched_end_char_idx = None;

        for (offset, &b_start) in char_starts[start_char_idx..].iter().enumerate() {
            let b_end = char_starts
                .get(start_char_idx + offset + 1)
                .copied()
                .unwrap_or(line.len());
            candidate.push_str(&line[b_start..b_end].to_lowercase());

            if candidate == pat_lower {
                matched_end_char_idx = Some(start_char_idx + offset + 1);
                break;
            }

            if !pat_lower.starts_with(&candidate) {
                break;
            }
        }

        if let Some(end_char_idx) = matched_end_char_idx {
            let byte_end = char_starts.get(end_char_idx).copied().unwrap_or(line.len());
            spans.push(MatchSpan {
                start: byte_start,
                end: byte_end,
            });
        }
    }

    spans
}

/// Formats a matched line with ANSI colors and an optional bold line-number prefix.
///
/// Out-of-bounds or non-boundary byte spans in `spans` are skipped rather than causing a panic when slicing `line`
///
/// ## Arguments
///
/// * `line_number` - 1-based line number shown when `show_line_numbers` is true
/// * `line` - Line text without trailing newline characters
/// * `spans` - Byte ranges within `line` to highlight
/// * `color` - Highlight color applied to matched ranges
/// * `show_line_numbers` - Prepends a bold `<line_number>:  ` prefix when true
///
/// ## Returns
///
/// The formatted line string ready for output.
///
/// ## Examples
///
/// ```rust
/// use grep::MatchSpan;
///
/// let spans = [MatchSpan { start: 6, end: 11 }];
/// let formatted = grep::format_line_match(3, "hello world", &spans, grep::Color::Blue, true);
/// println!("{formatted}");
/// ```
pub fn format_line_match<L, S>(
    line_number: u64,
    line: L,
    spans: S,
    color: Color,
    show_line_numbers: bool,
) -> String
where
    L: AsRef<str>,
    S: AsRef<[MatchSpan]>,
{
    fn inner(
        line_number: u64,
        line: &str,
        spans: &[MatchSpan],
        color: Color,
        show_line_numbers: bool,
    ) -> String {
        let mut highlighted = String::with_capacity(line.len());
        let mut cursor = 0;

        for span in spans {
            if span.start < cursor || span.end > line.len() || span.start > span.end {
                continue;
            }

            if !line.is_char_boundary(span.start) || !line.is_char_boundary(span.end) {
                continue;
            }

            highlighted.push_str(&line[cursor..span.start].normal().to_string());
            highlighted.push_str(&line[span.start..span.end].color(color).to_string());
            cursor = span.end;
        }

        highlighted.push_str(&line[cursor..].normal().to_string());

        if show_line_numbers {
            format!("{}{highlighted}", format!("{line_number}:  ").bold())
        } else {
            highlighted
        }
    }

    inner(
        line_number,
        line.as_ref(),
        spans.as_ref(),
        color,
        show_line_numbers,
    )
}

/// Reads lines from `reader` and prints formatted output for every line with matches.
///
/// Line numbers start at `1` for the first line read from `reader`
///
/// ## Arguments
///
/// * `reader` - Buffered input source yielding lines
/// * `config` - Search settings controlling matching, color, and line numbers
///
/// ## Errors
///
/// Returns an error if reading a line from `reader` fails
///
/// ## Examples
///
/// ```rust
/// use grep::{SearchConfig, run_on_reader, validate_pattern};
/// use std::io::{Cursor, stdout};
///
/// let pattern = "needle";
/// validate_pattern(pattern).unwrap();
///
/// let config = SearchConfig::new(pattern).line_numbers(true);
/// let input = Cursor::new(b"first line\nsecond needle line\n");
/// let mut out = stdout().lock();
/// run_on_reader(input, &config, &mut out).unwrap();
/// // Ok::<(), grep::Error>(())
/// ```
pub fn run_on_reader<R, S, W>(mut reader: R, config: S, mut writer: W) -> Result<()>
where
    R: BufRead,
    S: AsRef<SearchConfig>,
    W: Write,
{
    fn inner(
        reader: &mut dyn BufRead,
        config: &SearchConfig,
        writer: &mut dyn Write,
    ) -> Result<()> {
        for (line_number, line_result) in (1_u64..).zip(reader.lines()) {
            let line = line_result?;
            let spans = find_matches(&line, &config.pattern, config.case_sensitive);

            if !spans.is_empty() {
                let formatted = format_line_match(
                    line_number,
                    &line,
                    &spans,
                    config.color,
                    config.line_numbers,
                );
                writeln!(writer, "{formatted}")?;
            }
        }

        Ok(())
    }

    inner(&mut reader, config.as_ref(), &mut writer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grep_search_config_builders_and_clamping() {
        let cfg = SearchConfig::new("needle")
            .path("Cargo.toml")
            .color(Color::Red)
            .jobs(0)
            .case_sensitive(true)
            .line_numbers(true);

        assert_eq!(cfg.pattern(), "needle");
        assert_eq!(cfg.path.as_deref(), Some(Path::new("Cargo.toml")));
        assert_eq!(cfg.color, Color::Red);
        assert_eq!(cfg.jobs, 1);
        assert!(cfg.case_sensitive);
        assert!(cfg.line_numbers);
    }

    #[test]
    fn test_grep_unicode_fallback_handles_length_changing_case_fold() {
        let line = "prefix İstanbul suffix";
        let needle_lower = format!("{}stanbul", "İ".to_lowercase());
        let spans = find_matches_unicode_fallback(line, &needle_lower);
        assert_eq!(spans.len(), 1);
        assert_eq!(&line[spans[0].start..spans[0].end], "İstanbul");
    }

    #[test]
    fn test_grep_unicode_fallback_handles_adjacent_matches() {
        let line = "İİ";
        let spans = find_matches_unicode_fallback(line, &"i\u{307}".to_lowercase());
        assert_eq!(spans.len(), 2);
        assert_eq!(&line[spans[0].start..spans[0].end], "İ");
        assert_eq!(&line[spans[1].start..spans[1].end], "İ");
    }

    #[test]
    fn test_grep_format_line_match_skips_invalid_spans_without_panicking() {
        let line = "é";
        let spans = [
            MatchSpan { start: 1, end: 2 },
            MatchSpan { start: 0, end: 99 },
        ];
        let formatted = format_line_match(1, line, spans, Color::Blue, false);
        assert!(formatted.contains("é"));
    }
}
