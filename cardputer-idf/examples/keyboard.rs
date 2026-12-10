use cardputer_idf::M5Cardputer;
use cardputer_idf::display::{GREEN, TextDatum};
use esp_idf_svc::hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let mut m5 = M5Cardputer::begin(Peripherals::take()?, true)?;
    m5.display.set_text_color(GREEN);
    m5.display.set_text_datum(TextDatum::MiddleCenter);
    m5.display.set_text_size(2);
    let (cx, cy) = (m5.display.width() / 2, m5.display.height() / 2);
    m5.display.draw_string("Press a Key", cx, cy);

    loop {
        m5.update();
        if m5.keyboard.is_change() {
            m5.display.clear();
            if m5.keyboard.is_key_pressed(b'a') {
                m5.display.draw_string("a Pressed", cx, cy);
            } else {
                m5.display.draw_string("Press a Key", cx, cy);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
