use std::fmt::Write;

use cardputer_idf::M5Cardputer;
use cardputer_idf::display::{BLACK, WHITE};
use esp_idf_svc::hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let mut m5 = M5Cardputer::begin(Peripherals::take()?, false)?;
    m5.display.set_text_size(2);
    m5.display.set_text_color_bg(WHITE, BLACK);

    loop {
        m5.update();
        let state = if m5.btn_a.was_hold() {
            Some("hold")
        } else if m5.btn_a.was_single_clicked() {
            Some("single click")
        } else if m5.btn_a.was_double_clicked() {
            Some("double click")
        } else {
            None
        };
        if let Some(state) = state {
            m5.display.clear();
            m5.display.set_cursor(0, 0);
            let _ = write!(
                m5.display,
                "{state}\nbattery {}%",
                m5.power.get_battery_level()
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
