# SysGlance

A lightweight Linux system information utility written in Rust.

SysGlance provides a customizable overview of your system
without requiring a shell interpreter or external Rust crates.

## Features

- System and hardware information
- Multiple Linux distribution support
- Custom ASCII logos
- Configurable color themes
- Persistent user configuration
- Package manager detection
- Execution benchmarking

## Building

Requirements:

- Rust
- Cargo
- Linux

Compile:

    cargo build --release

Run:

    ./target/release/sysglance

## Commands

    sysglance --help
    sysglance --version
    sysglance --logo orbit
    sysglance --theme cyan
    sysglance --logo-file logo.txt
    sysglance --no-logo
    sysglance --no-color
    sysglance --benchmark

## Configuration

Default configuration file:

    ~/.config/sysglance/config.conf

Example:

    logo=orbit
    theme=green
    color=true

## Custom logos

Custom ASCII logos are supported.

The current limits are:

- 4096 bytes
- 60 columns
- 40 lines
- Printable ASCII characters only

## Development

Run the automated tests:

    cargo test

SysGlance is an independent Tarnix project.

Developed by AgustinDash.
