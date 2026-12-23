// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

mod types;

use crate::types::{Device, DeviceSort};
use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use nusb::{DeviceInfo, MaybeFuture, list_devices};
use std::process::exit;
use tabela::{CellStyle, Table};

const NAME: &str = env!("CARGO_BIN_NAME");

#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None)]
struct App {
    #[arg(short, long, help = "Filter by driver")]
    driver: Option<String>,

    #[arg(short, long, help = "Sort by", default_value_t, value_enum)]
    sort: DeviceSort,

    #[arg(short, long, help = "Reverse sort order", default_value_t)]
    reverse: bool,
}

fn main() {
    if let Err(e) = main_impl() {
        eprintln!("{}", format!("{NAME}: {e:?}").red());
        exit(1);
    }
}

fn main_impl() -> Result<()> {
    let args = App::parse();
    let App { sort, reverse, .. } = args;
    let driver = args.driver.map(|s| s.trim().to_lowercase());

    let raw_devices: Vec<DeviceInfo> = list_devices().wait()?.collect();
    let mut devices: Vec<Device<'_>> = raw_devices
        .iter()
        .map(|d_info| map_device(d_info))
        .filter(|d| {
            if let Some(driver) = driver.as_deref() {
                d.driver
                    .as_ref()
                    .is_some_and(|dr| dr.trim().to_lowercase() == driver)
            } else {
                true
            }
        })
        .collect();

    sort_devices(&mut devices, sort);

    if reverse {
        devices.reverse();
    }

    let devices_ref: Vec<&Device<'_>> = devices.iter().collect();
    let table = Table::new(&devices_ref)
        .with_header(
            &["ID", "ADDR", "PORT", "NAME", "DRIVER", "SERIAL"],
            None,
            Some(CellStyle::Bold),
            None,
        )
        .with_separator("  ");

    println!("{}", table.format()?);

    Ok(())
}

fn map_device(d: &DeviceInfo) -> Device<'_> {
    let vid = d.vendor_id();
    let pid = d.product_id();
    let addr = d.device_address();

    #[cfg(windows)]
    let port = d.port_number();
    #[cfg(not(windows))]
    let port = 0;

    let name = match (d.manufacturer_string(), d.product_string()) {
        (Some(m), Some(p)) => format!("{m} {p}"),
        (None, Some(p)) => p.to_string(),
        (Some(m), None) => m.to_string(),
        (None, None) => "<unknown device>".to_string(),
    };

    #[cfg(windows)]
    let driver = d.driver().map(Into::into);
    #[cfg(not(windows))]
    let driver = None;

    Device {
        vid,
        pid,
        addr,
        port,
        name: name.into(),
        driver,
        serial: d.serial_number().map(Into::into),
    }
}

fn sort_devices(devices: &mut Vec<Device<'_>>, sort: DeviceSort) {
    match sort {
        DeviceSort::Id => devices.sort_unstable_by(|a, b| {
            (a.vid, a.pid, a.serial.as_deref(), a.addr, a.port).cmp(&(
                b.vid,
                b.pid,
                b.serial.as_deref(),
                b.addr,
                b.port,
            ))
        }),

        DeviceSort::Addr => devices.sort_unstable_by_key(|d| d.addr),
        DeviceSort::Port => devices.sort_unstable_by_key(|d| d.port),
        DeviceSort::Name => devices.sort_unstable_by(|a, b| a.name.cmp(&b.name)),
        DeviceSort::Driver => devices.sort_unstable_by(|a, b| a.driver.cmp(&b.driver)),
        DeviceSort::Serial => devices.sort_unstable_by(|a, b| a.serial.cmp(&b.serial)),
    }
}
