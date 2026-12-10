use cardputer_idf::M5Cardputer;
use cardputer_idf::display::{BLACK, RED, WHITE};
use esp_idf_svc::hal::peripherals::Peripherals;

const RECORD_LENGTH: usize = 240;
const RECORD_SAMPLERATE: u32 = 17000;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let mut m5 = M5Cardputer::begin(Peripherals::take()?, false)?;
    m5.speaker.end();
    m5.mic.begin();
    m5.display.fill_circle(70, 15, 8, RED);
    m5.display.draw_string("REC", 90, 8);

    let mut data = [0i16; RECORD_LENGTH];
    let mut prev = [(0i32, 0i32); RECORD_LENGTH];
    let mid = m5.display.height() / 2;
    loop {
        m5.update();
        if !m5.mic.record(&mut data, RECORD_SAMPLERATE) {
            continue;
        }
        let w = (m5.display.width() as usize).min(RECORD_LENGTH - 1);
        for x in 0..w {
            let (y, h) = prev[x];
            m5.display.draw_fast_vline(x as i32, y, h, BLACK);
            let (a, b) = ((data[x] >> 6) as i32, (data[x + 1] >> 6) as i32);
            let (y1, y2) = (a.min(b), a.max(b));
            prev[x] = (mid + y1, y2 - y1 + 1);
            m5.display
                .draw_fast_vline(x as i32, mid + y1, y2 - y1 + 1, WHITE);
        }
    }
}
