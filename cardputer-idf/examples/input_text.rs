use cardputer_idf::M5Cardputer;
use esp_idf_svc::hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let mut m5 = M5Cardputer::begin(Peripherals::take()?, true)?;
    let mut data = String::from("> ");
    m5.display.set_text_size(2);
    m5.display.print(&data);

    loop {
        m5.update();
        if m5.keyboard.is_change() && m5.keyboard.is_pressed() > 0 {
            let state = m5.keyboard.keys_state();
            data.extend(state.word.iter().map(|&c| c as char));
            if (state.backspace || state.del) && data.len() > 2 {
                data.pop();
            }
            if state.enter {
                log::info!("{}", &data[2..]);
                data.truncate(2);
            }
            m5.display.clear();
            m5.display.set_cursor(0, 0);
            m5.display.print(&data);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
