// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use divan::{Bencher, black_box};
use grep::{self as lib, Color, MatchSpan};
use std::io::{Cursor, sink};

fn main() {
    divan::main();
}

#[divan::bench]
fn default_jobs() -> usize {
    lib::default_jobs()
}

#[divan::bench]
fn find_matches() -> Vec<MatchSpan> {
    lib::find_matches(black_box("foo Foo foo"), black_box("foo"), black_box(true))
}

#[divan::bench]
fn format_line_match(b: Bencher) {
    let spans = lib::find_matches("foo Foo foo", "foo", false);

    b.bench(|| {
        black_box(lib::format_line_match(
            black_box(10),
            black_box("dummy"),
            black_box(&spans),
            black_box(Color::Red),
            true,
        ))
    });
}

#[divan::bench]
fn run_on_reader(b: Bencher) {
    let pattern = "needle";
    lib::validate_pattern(pattern).unwrap();
    let config = lib::SearchConfig::new(pattern).line_numbers(true);

    b.with_inputs(|| Cursor::new(b"first line\nsecond needle line\n"))
        .bench_values(|input| {
            lib::run_on_reader(black_box(input), black_box(&config), black_box(&mut sink()))
                .unwrap();
            black_box(());
        });
}

#[divan::bench]
fn validate_pattern() {
    lib::validate_pattern(black_box("needle")).unwrap();
    black_box(());
}
