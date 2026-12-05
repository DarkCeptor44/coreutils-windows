// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use std::path::PathBuf;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("pattern cannot be empty")]
    EmptyPattern,

    #[error("path is not a file: {0}")]
    NotAFile(PathBuf),

    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),
}
