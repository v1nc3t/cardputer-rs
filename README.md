# cardputer-rs

A Rust library for the [M5Stack Cardputer](https://docs.m5stack.com/en/core/Cardputer) and [Cardputer-Adv](https://docs.m5stack.com/en/core/Cardputer-Adv) (ESP32-S3), on ESP-IDF with the Rust standard library. It is a rewrite of M5Stack's C++ [M5Cardputer](https://github.com/m5stack/M5Cardputer) library.

**Status:** everything in M5Cardputer is ported and builds, but it has not been tested on a device yet.

## Crates

| Folder | What it is | Where it runs |
|---|---|---|
| [`cardputer-core`](cardputer-core) | Logic with no hardware code: key maps, keyboard state, button, battery math, speaker mixer, mic filter, TCA8418 driver (on `embedded-hal`). `no_std`. | Any target. Tests run on your PC. |
| [`cardputer-idf`](cardputer-idf) | The board library: `M5Cardputer` with screen, keyboard, button, speaker, mic, battery and I2C. Built on [esp-idf-svc](https://github.com/esp-rs/esp-idf). | The Cardputer |

Your project only needs `cardputer-idf`; it re-exports `cardputer-core`.

## Usage

```rust
use cardputer_idf::M5Cardputer;
use esp_idf_svc::hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    let mut m5 = M5Cardputer::begin(Peripherals::take()?, true)?;
    m5.display.draw_string("Hello", 10, 10);
    loop {
        m5.update();
        if m5.keyboard.is_key_pressed(b'a') {
            m5.speaker.tone(4000.0, 20);
        }
    }
}
```

See [`cardputer-idf/examples`](cardputer-idf/examples).

## Names

C++ names become Rust case: `M5Cardputer.Keyboard.isKeyPressed('a')` is `m5.keyboard.is_key_pressed(b'a')`.

| C++ | Rust |
|---|---|
| `M5Cardputer.begin(cfg, true)` | `M5Cardputer::begin(Peripherals::take()?, true)?` |
| `Display` / `Lcd` | `display` (also an `embedded-graphics` `DrawTarget`) |
| `Keyboard`, `BtnA`, `Power`, `Speaker`, `Mic` | `keyboard`, `btn_a`, `power`, `speaker`, `mic` |
| `In_I2C`, `Ex_I2C` | `in_i2c`, `ex_i2c` |
| `KeysState::fn` | `KeysState::fn_` |
| `Keyboard_Class`, `Button_Class`, `I2C_Class` | `Keyboard`, `Button`, `I2c` |
| `TFT_RED`, `RED` | same names, as `Rgb565` |

Differences:

- `begin` takes the ESP32 peripherals. What the board does not use (Wi-Fi modem, SD card, LED and IR pins, the Adv's EXT pins) is in `m5.rest`.
- Methods with default arguments have a short and a full form: `tone(freq, ms)` and `tone_channel(freq, ms, channel, stop_current_sound)`.
- `speaker.play_raw` and `play_wav` take `&'static` data (for example from `include_bytes!`).
- `mic.record` blocks until the buffer is full, so `is_recording` is always 0.
- Text uses `embedded-graphics` mono fonts (`set_font`) instead of the M5GFX fonts.
- The screen starts in rotation 1 (landscape), the one the C++ examples set.

## Features

| Part | Cardputer | Cardputer-Adv |
|---|---|---|
| Screen (ST7789, 240x135) and backlight | ✓ | ✓ |
| Keyboard | ✓ (key matrix) | ✓ (TCA8418) |
| Button G0 | ✓ | ✓ |
| Speaker | ✓ (I2S amp) | ✓ (ES8311 codec) |
| Microphone | ✓ (PDM) | ✓ (ES8311 codec) |
| Battery level | ✓ | ✓ |
| Grove port (I2C) | ✓ | ✓ |

The RGB LED, microSD card and IR LED are not part of M5Cardputer; their pins are in `m5.rest` for `esp-idf-svc` drivers.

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
cd cardputer-idf && cargo run --example keyboard   # flash the Cardputer and show its output (Ctrl+C to exit)
```

If flashing fails, put the Cardputer in download mode: hold the G0 button while you plug in the USB cable.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

Parts of this library are ported from M5Stack's [M5Cardputer](https://github.com/m5stack/M5Cardputer), [M5Unified](https://github.com/m5stack/M5Unified) and [M5GFX](https://github.com/m5stack/M5GFX) (MIT License, Copyright (c) M5Stack).
