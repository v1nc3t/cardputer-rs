//! Hardware-free parts of the Cardputer library.
//!
//! Everything here is plain Rust logic with no ESP32 code, so it builds for any target
//! and its tests run on your PC with `cargo test`. The `cardputer-idf` crate uses it on the device.

// `no_std`: this crate does not use the standard library, so it also works with no_std
// frameworks such as esp-hal. Tests still get `std`, because the test runner needs it.
#![cfg_attr(not(test), no_std)]

pub mod adafruit_tca8418;
pub mod button;
pub mod keyboard;
pub mod mic;
pub mod power;
pub mod speaker;

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
