//! First program: prints to the serial monitor once a second.
//!
//! Run it with `cargo run --example hello` (from the cardputer-idf folder).

use std::thread;
use std::time::Duration;

fn main() {
    // Must be called once, or some ESP-IDF runtime patches may not be linked in
    esp_idf_svc::sys::link_patches();
    // Sends the `log` crate's output (log::info! and friends) to the ESP-IDF logger
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Hello from the Cardputer!");

    let mut seconds = 0;
    loop {
        log::info!("Running for {seconds} s");
        seconds += 1;
        // Sleeping lets other tasks run (and keeps the watchdog happy)
        thread::sleep(Duration::from_secs(1));
    }
}
