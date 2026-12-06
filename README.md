# unixfetch

A small, portable Linux system-information utility written in Rust, inspired by Fastfetch.

## Goals

- No X11, XCB, Wayland, or GUI dependencies.
- No unnecessary third-party dependencies.
- Graceful operation on headless systems and minimal Linux installations.
- Read-only system discovery through `/proc`, `/etc/os-release`, sysfs, and environment variables.
- ASCII distribution logos built directly into the executable.
- Missing information is reported as unavailable rather than treated as fatal.

## Features

- Linux distribution detection
- ASCII logos for popular Linux distributions
- Big and small logo variants
- Kernel version
- Hostname
- System uptime
- CPU model
- Memory usage
- Shell and desktop session detection
- Terminal detection
- Human-readable and JSON output
- Optional color output

## Build

```sh
cargo build --release
./target/release/unixfetch
```

Install locally:

```sh
install -Dm755 target/release/unixfetch "$HOME/.local/bin/unixfetch"
```

## Usage

```sh
unixfetch
unixfetch --small
unixfetch --json
unixfetch --no-color
unixfetch --help
unixfetch --version
```

## Portability

The project currently targets Linux and is designed to work across different Linux distributions.

It relies on standard Linux interfaces such as `/proc`, `/etc/os-release`, sysfs, and environment variables. Not all distributions expose identical information, so unavailable values are displayed as `Unknown` or omitted where appropriate.

The ASCII logos are embedded into the executable at compile time. No external asset directory is required to run unixfetch.

The release profile optimizes the binary for size and performance, but the result is not guaranteed to be fully static. Static linking depends on the target toolchain and C runtime.

## Project structure

```text
unixfetch/
├── ascii/
│   ├── big/
│   └── small/
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── output.rs
│   ├── system.rs
│   ├── logo/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   └── renderer.rs
│   └── modules/
│       ├── mod.rs
│       ├── os.rs
│       ├── kernel.rs
│       ├── hostname.rs
│       ├── uptime.rs
│       ├── cpu.rs
│       ├── memory.rs
│       └── session.rs
├── Cargo.toml
└── README.md
```

## License

MIT