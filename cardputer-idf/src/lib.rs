//! Rust board library for the M5Stack Cardputer and Cardputer-Adv, on ESP-IDF (std).
//!
//! A Rust version of M5Stack's C++ `M5Cardputer` library. Modules to add as you go
//! (see plan.md for the order):
//!
//! - `pins`: which GPIO does what
//! - `button`: the G0 button
//! - `display`: the 240x135 ST7789 screen and its backlight
//! - `keyboard`: the 56-key keyboard (key matrix on the Cardputer, TCA8418 chip on the Adv)
//! - `battery`: battery voltage and level
//! - `led`: the RGB LED
//! - `speaker` and `mic`: audio out and in
//! - `sd`: the microSD card
//! - `ir`: the infrared LED
//! - `i2c`: the Grove port and the Adv's internal bus
//! - `Cardputer`: one struct that sets everything up, like `M5Cardputer.begin()`

/// The hardware-free logic, re-exported so users only need this crate.
pub use cardputer_core;
