# Nobelium OS

A basic x64 UEFI operating system written in Rust.
Based on [Philipp's tutorial posts](https://os.phil-opp.com/) and [OSDev resources](https://wiki.osdev.org/Expanded_Main_Page).

## Prerequisites

Install [Rust](https://www.rust-lang.org/tools/install) and [QEMU](https://www.qemu.org/download/).

> [!IMPORTANT]
> It runs on latest Rust nightly.

## Usage

Run `rustup upgrade` to ensure all needed components are in place.

Then, just run `cargo run --bin qemu-bios` or `cargo run --bin qemu-uefi` to build and run the OS.

## License

This project is licensed under [MIT](LICENSE).
