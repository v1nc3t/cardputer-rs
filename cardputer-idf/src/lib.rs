//! Rust board library for the M5Stack Cardputer and Cardputer-Adv, on ESP-IDF (std).
//! A port of M5Stack's C++ `M5Cardputer` library.

pub mod display;
mod es8311;
pub mod i2c;
pub mod keyboard;
pub mod m5cardputer;
pub mod mic;
pub mod power;
pub mod speaker;

pub use cardputer_core;
pub use cardputer_core::button::{Button, ButtonState};
pub use embedded_graphics;
pub use esp_idf_svc;
pub use m5cardputer::{Board, M5Cardputer, millis};
