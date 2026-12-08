use std::thread::sleep;
use std::time::Duration;

use cardputer_idf::M5Cardputer;
use esp_idf_svc::hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let mut m5 = M5Cardputer::begin(Peripherals::take()?, false)?;
    m5.display.draw_string("Buzzer Test", 10, 10);

    loop {
        m5.speaker.tone(10000.0, 100);
        sleep(Duration::from_secs(1));
        m5.speaker.tone(4000.0, 20);
        sleep(Duration::from_secs(1));
    }
}
