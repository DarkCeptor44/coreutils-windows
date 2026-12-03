# touch

A Rust implementation of `touch`, built for Windows first but cross-platform in theory. It only creates files and sets an optional file size. Setting a non-zero size fills the file with zero bytes.

## AI Disclosure

This project is not vibecoded. I have been coding for more than 10 years, 2 of them in Rust. AI is only used for debugging assistance and naming.

## Installation

You can grab a prebuilt binary from [releases](https://github.com/DarkCeptor44/coreutils-windows/releases) or build it yourself:

```bash
cargo install --git https://github.com/DarkCeptor44/coreutils-windows touch
```

## MSRV

The minimum supported Rust version is:

| Version | Edition | MSRV |
| --- | --- | --- |
| `0.1.1` | 2024 | 1.88.0 |
| `0.1.0` | 2024 | 1.85.0 |

## Usage

```bash
$ touch -h
Create empty files or files with a specific filesize

Usage: touch [OPTIONS] <PATH> [SIZE]

Arguments:
  <PATH>  File to create
  [SIZE]  File size in bytes or human-readable format (e.g., 1M, 2G)

Options:
  -f, --force    Overwrite the file if it already exists
  -h, --help     Print help
  -V, --version  Print version
```

## Size Behavior

Passing `[SIZE]` sets the file length to the parsed byte count, filling the file with zero bytes (`0x00`). Omitting `[SIZE]` creates a 0-byte file.

## CLI Benchmarks

- **Machine:** Ryzen 7 3800X, RTX 2070 Super, 32GB DDR4 RAM
- **Command:**

    ```bash
    hyperfine --warmup 10 "touch testfile -f" "touch testfile 2m -f" "touch testfile 3g -f" --export-markdown=windows.md
    ```

| Command | Mean Wall Time [ms] | Change | Factor |
| --- | --- | --- | --- |
| `touch testfile -f` (0 B) | 9.5 ± 0.6 | - | - |
| `touch testfile 2m -f` (2 MIB) | 9.8 ± 0.6 | +3.6% | - |
| `touch testfile 3g -f` (3 GiB) | 18.6 ± 69.4 | +96.2% | (2.0x slower) |

## Audits

Refer to [audits](../README.md#audits)

## License

This project is licensed under the [Mozilla Public License, version 2.0](https://www.mozilla.org/en-US/MPL/2.0/). See the [LICENSE](../LICENSE) file for details.
