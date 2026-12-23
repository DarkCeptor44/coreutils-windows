// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use clap::ValueEnum;
use std::borrow::Cow;
use tabela::{Alignment, Cell, Row};

#[derive(Debug)]
pub struct Device<'a> {
    pub vid: u16,
    pub pid: u16,
    pub addr: u8,
    pub port: u32,
    pub name: Cow<'a, str>,
    pub driver: Option<Cow<'a, str>>,
    pub serial: Option<Cow<'a, str>>,
}

impl Row for &Device<'_> {
    fn as_row(&self) -> Vec<Cell> {
        vec![
            Cell::new(format!("{:04x}:{:04x}", self.vid, self.pid)),
            Cell::new(format!("{:03}", self.addr)).with_alignment(Alignment::Center),
            Cell::new(format!("{:02}", self.port)).with_alignment(Alignment::Center),
            Cell::new(&self.name),
            Cell::new(self.driver.as_ref().map_or("", |v| v)),
            Cell::new(self.serial.as_ref().map_or("", |v| v)),
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, ValueEnum, Default)]
pub enum DeviceSort {
    #[default]
    Id,
    Addr,
    Port,
    Name,
    Driver,
    Serial,
}
