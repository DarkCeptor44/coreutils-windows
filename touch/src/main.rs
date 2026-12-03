// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use anyhow::{Context, Result, anyhow, bail};
use clap::Parser;
use colored::Colorize;
use std::{fs::OpenOptions, path::PathBuf, process::exit};

const NAME: &str = env!("CARGO_BIN_NAME");

#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None)]
struct App {
    #[arg(help = "File to create")]
    path: PathBuf,

    #[arg(help = "File size in bytes or human-readable format (e.g., 1M, 2G)")]
    size: Option<String>,

    #[arg(
        short,
        long,
        help = "Overwrite the file if it already exists",
        default_value_t
    )]
    force: bool,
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
        path,
        size: mut size_opt,
        force,
    } = args;

    if path.is_file() && !force {
        return Err(anyhow!("file already exists"));
    }

    if let Some(s) = size_opt.as_ref()
        && s.trim().is_empty()
    {
        size_opt = None;
    }

    let mut opts = OpenOptions::new();
    opts.write(true);

    if force {
        opts.create(true).truncate(true);
    } else {
        opts.create_new(true);
    }

    let file = opts.open(&path).context("failed to open file")?;
    let size = parse_size(size_opt.as_deref())?;
    file.set_len(size).context("failed to set file size")?;

    Ok(())
}

fn parse_size(size_opt: Option<&str>) -> Result<u64> {
    let Some(raw) = size_opt else {
        return Ok(0);
    };

    let s = raw.trim();
    if s.is_empty() {
        bail!("size cannot be empty");
    }

    if let Ok(bytes) = s.parse::<u64>() {
        return Ok(bytes);
    }

    let split_idx = s
        .char_indices()
        .find(|&(_, c)| !c.is_ascii_digit())
        .map_or(s.len(), |(i, _)| i);
    let (num_part, unit_part) = s.split_at(split_idx);
    let num_part = num_part.trim();
    let unit = unit_part.trim().to_ascii_lowercase();

    if num_part.is_empty() {
        bail!("missing numeric value in size `{raw}`");
    }

    let value: u64 = num_part
        .parse()
        .context(anyhow!("invalid number in size `{raw}`"))?;
    let multiplier: u64 = match unit.as_str() {
        "" | "b" => 1,
        "k" | "kb" | "kib" => 1024,
        "m" | "mb" | "mib" => 1024 * 1024,
        "g" | "gb" | "gib" => 1024 * 1024 * 1024,
        "t" | "tb" | "tib" => 1024 * 1024 * 1024 * 1024,
        _ => bail!("unknown size suffix '{unit}' in '{raw}'"),
    };

    value
        .checked_mul(multiplier)
        .context(anyhow!("size overflow for `{raw}`"))
}
