# cardputer-rs

A Rust library for the [M5Stack Cardputer](https://docs.m5stack.com/en/core/Cardputer) and [Cardputer-Adv](https://docs.m5stack.com/en/core/Cardputer-Adv) (ESP32-S3), on ESP-IDF with the Rust standard library. It is a rewrite of M5Stack's C++ [M5Cardputer](https://github.com/m5stack/M5Cardputer) library.

**Status:** early work in progress. Nothing works yet besides a hello world.

## Crates

| Folder | What it is | Where it runs |
|---|---|---|
| [`cardputer-core`](cardputer-core) | Logic with no hardware code: key maps, keyboard state, battery math, chip drivers written against `embedded-hal`. `no_std`. | Any target. Tests run on your PC. |
| [`cardputer-idf`](cardputer-idf) | The board library: screen, keyboard, button, speaker, mic, battery, LED, SD card, IR, I2C. Built on [esp-idf-svc](https://github.com/esp-rs/esp-idf). | The Cardputer |

## Planned features

| Part | Cardputer | Cardputer-Adv |
|---|---|---|
| Screen (ST7789, 240x135) and backlight | ☐ | ☐ |
| Keyboard | ☐ (key matrix) | ☐ (TCA8418) |
| Button G0 | ☐ | ☐ |
| Speaker | ☐ (I2S amp) | ☐ (ES8311 codec) |
| Microphone | ☐ (PDM) | ☐ (ES8311 codec) |
| Battery level | ☐ | ☐ |
| RGB LED | ☐ | ☐ |
| microSD card | ☐ | ☐ |
| IR transmitter | ☐ | ☐ |
| Grove port (I2C) | ☐ | ☐ |

## Setup

1. Install Rust with [rustup](https://rustup.rs).
2. Install the ESP32 toolchain and tools:
   ```bash
   cargo install espup espflash ldproxy --locked
   espup install
   echo '. ~/export-esp.sh' >> ~/.zshrc   # or ~/.bashrc; then open a new terminal
   ```
3. On Linux, your user needs to be in the `dialout` group to use the serial port.

## Build and run

```bash
cd cardputer-core && cargo test                 # tests on your PC

cd cardputer-idf && cargo build                 # first build downloads ESP-IDF (~2 GB) and takes a while
cd cardputer-idf && cargo run --example hello   # flash the Cardputer and show its output (Ctrl+C to exit)
```

If flashing fails, put the Cardputer in download mode: hold the G0 button while you plug in the USB cable.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

Parts of this library are ported from M5Stack's [M5Cardputer](https://github.com/m5stack/M5Cardputer), [M5Unified](https://github.com/m5stack/M5Unified) and [M5GFX](https://github.com/m5stack/M5GFX) (MIT License, Copyright (c) M5Stack).
