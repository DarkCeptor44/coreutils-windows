// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use clap::Parser;
use colored::Colorize;
use std::process::exit;
use sysinfo::{MemoryRefreshKind, System};
use tabela::{Cell, CellStyle, Color, Row, Table};

const NAME: &str = env!("CARGO_BIN_NAME");

#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None)]
struct App;

fn main() {
    App::parse();

    let Ok(mut sys) = System::new() else {
        eprintln!("{}", format!("{NAME}: Failed to get system info").red());
        exit(1);
    };

    sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());

    let total = human_bytes(sys.total_memory());
    let used = human_bytes(sys.used_memory());
    let available = human_bytes(sys.available_memory());
    let mem_info = MemInfo {
        total,
        used,
        available,
    };

    let info_ref: Vec<&MemInfo> = vec![&mem_info];
    let table = Table::new(&info_ref)
        .with_header(
            &["Total", "Used", "Available"],
            Some(Color::Cyan),
            Some(CellStyle::Bold),
            None,
        )
        .with_separator("  ");

    println!("{}", table.format().unwrap_or_default());
}

struct MemInfo {
    total: String,
    used: String,
    available: String,
}

impl Row for &MemInfo {
    fn as_row(&self) -> Vec<Cell> {
        vec![
            Cell::new(&self.total),
            Cell::new(&self.used),
            Cell::new(&self.available),
        ]
    }
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];

    #[allow(clippy::cast_precision_loss)]
    let mut bytes = bytes as f64;
    let mut idx = 0;

    while bytes >= 1024.0 && idx < UNITS.len() - 1 {
        bytes /= 1024.0;
        idx += 1;
    }

    let n = usize::from(idx != 0);
    format!("{bytes:.n$} {}", UNITS[idx])
}

#[test]
fn test_human_bytes() {
    assert_eq!(human_bytes(0), "0 B");
    assert_eq!(human_bytes(42), "42 B");
    assert_eq!(human_bytes(735), "735 B");
    assert_eq!(human_bytes(1023), "1023 B");
    assert_eq!(human_bytes(1024), "1.0 KiB");
    assert_eq!(human_bytes(1025), "1.0 KiB");
    assert_eq!(human_bytes(1536), "1.5 KiB");
    assert_eq!(human_bytes(2304), "2.2 KiB");
    assert_eq!(human_bytes(9999), "9.8 KiB");
    assert_eq!(human_bytes(104_856), "102.4 KiB");
    assert_eq!(human_bytes(1_048_576), "1.0 MiB");
    assert_eq!(human_bytes(1_234_567), "1.2 MiB");
    assert_eq!(human_bytes(52_428_800), "50.0 MiB");
    assert_eq!(human_bytes(1_073_741_824), "1.0 GiB");
    assert_eq!(human_bytes(1_503_238_553), "1.4 GiB");
}
