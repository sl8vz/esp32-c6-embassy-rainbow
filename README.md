# esp32-c6-embassy

Simple ESP32-C6 Rust project using `esp-hal`, `esp-rtos`, and Embassy async tasks.

## What this project does

- Runs an Embassy task that logs `Hello world from embassy!` every second.
- Drives a WS2812 (NeoPixel-style) LED over SPI (GPIO8) with a rainbow animation.
- Includes a minimal embedded test (`hello_test`) using `embedded-test`.

Main application entry point: `src/bin/main.rs`

## Hardware/target

- MCU: ESP32-C6
- Rust target: `riscv32imac-unknown-none-elf`
- Runner: `probe-rs run --chip=esp32c6 ...` (configured in `.cargo/config.toml`)

## Prerequisites

- Rust toolchain with `rust-src` component
- Probe/debug hardware supported by `probe-rs`
- `probe-rs` CLI installed

## Build and run

```bash
cargo run
```

This will build for `riscv32imac-unknown-none-elf`, flash, and run via `probe-rs`.

## Run tests on device

```bash
cargo test
```

The embedded test target is defined in `tests/hello_test.rs`.

## Notes

- Logging level is set with `DEFMT_LOG=info` in `.cargo/config.toml`.
- The project is `no_std`/`no_main` and uses `defmt` + `esp-backtrace`.
