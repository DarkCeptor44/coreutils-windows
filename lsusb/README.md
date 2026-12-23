# lsusb

A Rust CLI to list all USB devices detected on the machine. Built for Windows first, but cross-platform in theory.

![usage](./assets/usage.png)

## AI Disclosure

This project is not vibecoded. I have been coding for more than 10 years, 2 of them in Rust. AI is only used for debugging assistance and naming.

## Installation

You can grab a prebuilt binary from [releases](https://github.com/DarkCeptor44/coreutils-windows/releases) or build it yourself:

```bash
cargo install --git https://github.com/DarkCeptor44/coreutils-windows lsusb
```

## MSRV

The minimum supported Rust version is:

| Version | Edition | MSRV |
| --- | --- | --- |
| `<= 0.1.1` | 2024 | 1.85.0 |

## Usage

```bash
$ lsusb -h
List USB devices

Usage: lsusb [OPTIONS]

Options:
  -d, --driver <DRIVER>  Filter by driver
  -s, --sort <SORT>      Sort by [default: id] [possible values: id, addr, port, name, driver, serial]
  -r, --reverse          Reverse sort order
  -h, --help             Print help
  -V, --version          Print version
```

## Benchmarks

- **Machine:** Ryzen 7 3800X, RTX 2070 Super, 32GB DDR4 RAM
- **Command:**

    ```bash
    hyperfine --warmup 10 lsusb --export-markdown=windows.md
    ```

| Command | Mean Wall Time [ms] | Change | Factor |
| --- | --- | --- | --- |
| `lsusb` | 10.7 ± 0.6 | - | - |

## Audits

Refer to [audits](../README.md#audits)

## License

This project is licensed under the [Mozilla Public License, version 2.0](https://www.mozilla.org/en-US/MPL/2.0/). See the [LICENSE](../LICENSE) file for details.
