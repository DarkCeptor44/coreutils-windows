# grep

A Rust implementation of `grep`, built for Windows first but cross-platform in theory.

![usage](./assets/usage.png)

## AI Disclosure

This project is not vibecoded. I have been coding for more than 10 years, 2 of them in Rust. AI is only used for debugging assistance and naming.

## Installation

### CLI

```bash
cargo install --git https://github.com/DarkCeptor44/coreutils-windows grep
```

Or grab a binary from [releases](https://github.com/DarkCeptor44/coreutils-windows/releases).

### Library

```bash
cargo add --git https://github.com/DarkCeptor44/coreutils-windows --no-default-features
```

Or:

```toml
[dependencies]
grep = { version = "0.1.0", git = "https://github.com/DarkCeptor44/coreutils-windows", default-features = false }
```

## MSRV

The minimum supported Rust version is:

| Version | Edition | MSRV |
| --- | --- | --- |
| `<= 0.1.0` | 2024 | 1.85.0 |

## Features

- [x] Basic search (case-insensitive by default)
- [x] Case-sensitive search
- [x] Line numbers
- [ ] Count (`-c`)
- [ ] Regex
- [ ] Glob

## Usage Example

To look for `needle` in a file or stdin:

```rust
use grep::{SearchConfig, default_jobs, run_on_reader, validate_pattern};
use std::{
    fs::OpenOptions,
    io::{BufReader, BufWriter, Write},
    path::PathBuf,
};

let pattern = "needle";
let path: Option<PathBuf> = Some("path/to/file".into()); // or None to use stdin
let color_str = "blue"; // or hexcode like #ff4500
let jobs = default_jobs(); // returns 75% of available cores

validate_pattern(pattern).unwrap();

let mut config = SearchConfig::new(pattern)
    .color(color_str)
    .jobs(jobs)
    .case_sensitive(false)
    .line_numbers(true);
let stdout = std::io::stdout();
let mut out = BufWriter::new(stdout.lock());

if let Some(path) = path {
    assert!(path.is_file(), "not a file: {}", path.display());

    config = config.path(&path);
    let file = OpenOptions::new().read(true).open(&path).unwrap();
    run_on_reader(BufReader::new(file), &config, &mut out).unwrap();
} else {
    let stdin = std::io::stdin();
    run_on_reader(stdin.lock(), &config, &mut out).unwrap();
}

out.flush().unwrap();
```

## CLI Benchmarks

- **Machine:** Ryzen 7 3800X, RTX 2070 Super, 32GB DDR4 RAM
- **Command:**

    ```bash
    hyperfine --warmup 10 "grep color Cargo.toml" "cat Cargo.toml | grep color" "cat Cargo.toml | findstr color" -S --export-markdown=windows.md
    ```

| Command | Mean Wall Time (ms) | Change | Factor |
| --- | --- | --- | --- |
| `grep color Cargo.toml` | 15.8 ± 1.2 | - | - |
| `cat Cargo.toml \| findstr color` | 25.0 ± 1.1 | +57.6% | (1.6x slower) |
| `cat Cargo.toml \| grep color` | 26.2 ± 2.7 | +65.5% | (1.7x slower) |

---

- **Command:**

    ```bash
    hyperfine --warmup 10 "grep color Cargo.toml" --command-name "grep color Cargo.toml (no shell)" --export-markdown=windows.md
    ```

| Command | Mean Wall Time (ms) | Change | Factor |
| --- | --- | --- | --- |
| `grep color Cargo.toml (no shell)` | 11.2 ± 0.8 | - | - |

## Library Benchmarks

```text
Timer precision: 100 ns
grep                  fastest       │ slowest       │ median        │ mean          │ samples │ iters
├─ default_jobs       368.5 ns      │ 424.7 ns      │ 371.6 ns      │ 371.4 ns      │ 100     │ 3200
├─ find_matches       103.6 ns      │ 216.1 ns      │ 106 ns        │ 108.4 ns      │ 100     │ 12800
├─ format_line_match  1.499 µs      │ 18.69 µs      │ 1.599 µs      │ 1.765 µs      │ 100     │ 100
├─ run_on_reader      2.074 µs      │ 3.387 µs      │ 2.087 µs      │ 2.114 µs      │ 100     │ 800
╰─ validate_pattern   0.236 ns      │ 0.587 ns      │ 0.239 ns      │ 0.258 ns      │ 100     │ 3276800
```

## Audits

Refer to [audits](../README.md#audits)

## License

This project is licensed under the [Mozilla Public License, version 2.0](https://www.mozilla.org/en-US/MPL/2.0/). See the [LICENSE](../LICENSE) file for details.
