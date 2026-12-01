// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use clap::Parser;
use colored::Colorize;
use std::{path::PathBuf, process::exit};
use sysinfo::{DiskKind, Disks};
use tabela::{Alignment, Cell, CellStyle, Color, Row, Table};

const NAME: &str = env!("CARGO_BIN_NAME");

#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None)]
struct App;

fn main() {
    App::parse();

    let Ok(disks) = Disks::new_with_refreshed_list() else {
        eprintln!(
            "{}",
            format!("{NAME}: Failed to get disk information").red()
        );
        exit(1);
    };

    let new_disks: Vec<DiskInfo> = disks
        .iter()
        .map(|disk| {
            let total_space = disk.total_space();
            let available_space = disk.available_space();
            let used_space = total_space - available_space;

            DiskInfo {
                name: disk.name().to_string_lossy().to_string(),
                mounted_at: disk.mount_point().to_path_buf(),
                file_system: disk.file_system().to_string_lossy().to_string(),
                type_: disk.kind(),
                free_space: available_space,
                removable: disk.is_removable(),
                total_space,
                used_space,
            }
        })
        .collect();
    let disks_ref: Vec<&DiskInfo> = new_disks.iter().collect();
    let table = Table::new(&disks_ref)
        .with_header(
            &[
                "Name",
                "Mounted At",
                "Total",
                "Used",
                "Free",
                "Filesystem",
                "Type",
                "Removable",
            ],
            Some(Color::Cyan),
            Some(CellStyle::Bold),
            None,
        )
        .with_separator("  ");

    println!("{}", table.format().unwrap_or_default());
}

struct DiskInfo {
    name: String,
    mounted_at: PathBuf,
    total_space: u64,
    used_space: u64,
    free_space: u64,
    file_system: String,
    type_: DiskKind,
    removable: bool,
}

impl Row for &DiskInfo {
    fn as_row(&self) -> Vec<Cell> {
        vec![
            Cell::new(&self.name),
            Cell::new(self.mounted_at.display()).with_alignment(Alignment::Center),
            Cell::new(human_bytes(self.total_space)).with_alignment(Alignment::Right),
            Cell::new(human_bytes(self.used_space)).with_alignment(Alignment::Right),
            Cell::new(human_bytes(self.free_space)).with_alignment(Alignment::Right),
            Cell::new(&self.file_system).with_alignment(Alignment::Center),
            Cell::new(self.type_),
            Cell::new(if self.removable { "Yes" } else { "No" }).with_alignment(Alignment::Center),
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
