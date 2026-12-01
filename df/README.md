# df

A Rust implementation of `df`, built for Windows first but cross-platform in theory.

![usage](./assets/usage.png)

## AI Disclosure

This project is not vibecoded. I have been coding for more than 10 years, 2 of them in Rust. AI is only used for debugging assistance and naming.

## Installation

You can grab a prebuilt binary from [releases](https://github.com/DarkCeptor44/coreutils-windows/releases) or build it yourself:

```bash
cargo install --git https://github.com/DarkCeptor44/coreutils-windows df
```

## MSRV

The minimum supported Rust version is:

| Version | Edition | MSRV |
| --- | --- | --- |
| `<= 0.1.0` | 2024 | 1.95.0 |

## Usage

```bash
$ df -h
Display used and free disk space across platforms

Usage: df

Options:
  -h, --help     Print help
  -V, --version  Print version
```

## CLI Benchmarks

- **Machine:** Ryzen 7 3800X, RTX 2070 Super, 32GB DDR4 RAM
- **Command:**

    ```bash
    hyperfine --warmup 10 df --export-markdown=windows.md
    ```

| Command | Mean Wall Time [ms] | Change | Factor |
| --- | --- | --- | --- |
| `df` | 10.5 ± 0.7 | - | - |

## Audits

Refer to [audits](../README.md#audits)

## License

This project is licensed under the [Mozilla Public License, version 2.0](https://www.mozilla.org/en-US/MPL/2.0/). See the [LICENSE](../LICENSE) file for details.
