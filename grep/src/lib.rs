// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

#![warn(missing_docs)]

//! # grep

mod error;

pub use crate::error::Error;
pub use colored::Color;

use crate::error::Result;
use colored::Colorize;
use std::{
    fs::OpenOptions,
    io::{BufRead, BufReader, stdin},
    num::NonZero,
    path::{Path, PathBuf},
    thread::available_parallelism,
};

#[derive(Debug, Clone)]
pub struct SearchConfig {
    pub pattern: String,
    pub path: Option<PathBuf>,
    pub color: Color,
    pub jobs: usize,
    pub case_sensitive: bool,
    pub line_numbers: bool,
}

impl AsRef<SearchConfig> for SearchConfig {
    fn as_ref(&self) -> &SearchConfig {
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchSpan {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineMatch {
    pub line_number: u64,
    pub line: String,
    pub spans: Vec<MatchSpan>,
}

pub fn default_jobs() -> usize {
    let cpus = available_parallelism().map_or(1, NonZero::get);
    ((cpus * 3) / 4).max(1)
}

pub fn validate_pattern(pattern: &str) -> Result<()> {
    if pattern.is_empty() {
        return Err(Error::EmptyPattern);
    }
    Ok(())
}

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

pub fn run<S>(config: S) -> Result<()>
where
    S: AsRef<SearchConfig>,
{
    fn inner(config: &SearchConfig) -> Result<()> {
        validate_pattern(&config.pattern)?;

        if let Some(path) = config.path.as_deref() {
            run_on_file(path, config)
        } else {
            let stdin = stdin();
            let lock = stdin.lock();

            run_on_reader(lock, config)
        }
    }

    inner(config.as_ref())
}

fn run_on_file(path: &Path, config: &SearchConfig) -> Result<()> {
    if !path.is_file() {
        return Err(Error::NotAFile(path.to_path_buf()));
    }

    let file = OpenOptions::new().read(true).open(path)?;
    let reader = BufReader::new(file);

    run_on_reader(reader, config)
}

pub fn run_on_reader<R, S>(mut reader: R, config: S) -> Result<()>
where
    R: BufRead,
    S: AsRef<SearchConfig>,
{
    fn inner(reader: &mut dyn BufRead, config: &SearchConfig) -> Result<()> {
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
                println!("{formatted}");
            }
        }

        Ok(())
    }

    inner(&mut reader, config.as_ref())
}
