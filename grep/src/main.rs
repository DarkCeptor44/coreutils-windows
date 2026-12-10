// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use anyhow::{Context, Result, anyhow, bail};
use clap::Parser;
use colored::Colorize;
use grep::{SearchConfig, default_jobs, run_on_reader, validate_pattern};
use std::{
    fs::OpenOptions,
    io::{BufReader, BufWriter, Write, stdin, stdout},
    path::PathBuf,
    process::exit,
};

const NAME: &str = env!("CARGO_BIN_NAME");

#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None)]
struct App {
    #[arg(help = "Pattern to search for")]
    pattern: String,

    #[arg(help = "Path to file")]
    path: Option<PathBuf>,

    #[arg(
        short,
        long,
        help = "Color to use for highlighting (accepts hexcode as well like `#ff0000`)",
        default_value = "blue"
    )]
    color: String,

    #[arg(short, long, help = "Number of threads to use", default_value_t = default_jobs())]
    jobs: usize,

    #[arg(short = 'C', long, help = "Use case-sensitive search", default_value_t)]
    case_sensitive: bool,

    #[arg(short, long, help = "Show line numbers", default_value_t)]
    line_numbers: bool,
}

fn main() {
    if let Err(e) = main_impl() {
        eprintln!("{}", format!("{NAME}: {e:?}").red());
        exit(1);
    }
}

fn main_impl() -> Result<()> {
    let args = App::parse();
    let App {
        pattern,
        path,
        color: color_str,
        case_sensitive,
        line_numbers,
        jobs,
    } = args;
    validate_pattern(&pattern)?;

    let mut config = SearchConfig::new(pattern)
        .color(color_str)
        .jobs(jobs)
        .case_sensitive(case_sensitive)
        .line_numbers(line_numbers);
    let stdout = stdout();
    let mut out = BufWriter::new(stdout.lock());

    if let Some(path) = path {
        if !path.is_file() {
            bail!("not a file: {}", path.display());
        }

        config = config.path(&path);
        let file = OpenOptions::new()
            .read(true)
            .open(&path)
            .context(anyhow!("failed to open `{}`", path.display()))?;
        run_on_reader(BufReader::new(file), &config, &mut out)?;
    } else {
        let stdin = stdin();
        run_on_reader(stdin.lock(), &config, &mut out)?;
    }

    out.flush()?;

    Ok(())
}
