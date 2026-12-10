use cardputer_core::mic::MicFilter;
use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::AnyIOPin;
use esp_idf_svc::hal::i2s::config::{
    Config, DataBitWidth, PdmRxClkConfig, PdmRxConfig, PdmRxGpioConfig, PdmRxSlotConfig, SlotMode,
    StdClkConfig, StdConfig, StdGpioConfig, StdSlotConfig,
};
use esp_idf_svc::hal::i2s::{I2S0, I2sDriver, I2sRx};

use crate::es8311;
use crate::i2c::I2c;

const PIN_DATA_IN: u8 = 46;
const PIN_WS: u8 = 43;
const PIN_BCK: u8 = 41;

#[derive(Clone, Copy, Debug)]
pub struct MicConfig {
    pub sample_rate: u32,
    pub magnification: u8,
    pub noise_filter_level: u8,
    pub dma_buf_len: usize,
    pub dma_buf_count: usize,
}

impl Default for MicConfig {
    fn default() -> Self {
        Self {
            sample_rate: 16000,
            magnification: 16,
            noise_filter_level: 0,
            dma_buf_len: 128,
            dma_buf_count: 8,
        }
    }
}

pub struct Mic {
    cfg: MicConfig,
    filter: MicFilter,
    driver: Option<I2sDriver<'static, I2sRx>>,
    codec: Option<I2c>,
    buf: Vec<u8>,
}

impl Mic {
    pub(crate) fn new(codec: Option<I2c>) -> Self {
        let cfg = MicConfig::default();
        Self {
            cfg,
            filter: MicFilter::new(cfg.magnification, cfg.noise_filter_level),
            driver: None,
            codec,
            buf: Vec::new(),
        }
    }

    pub fn config(&self) -> MicConfig {
        self.cfg
    }

    pub fn set_config(&mut self, cfg: MicConfig) {
        let restart = self.is_running() && cfg.sample_rate != self.cfg.sample_rate;
        self.cfg = cfg;
        self.filter.magnification = cfg.magnification;
        self.filter.noise_filter_level = cfg.noise_filter_level;
        if restart {
            self.end();
            self.begin();
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        self.set_config(MicConfig {
            sample_rate,
            ..self.cfg
        });
    }

    pub fn begin(&mut self) -> bool {
        if self.is_running() {
            return true;
        }
        let channel = Config::new()
            .dma_buffer_count(self.cfg.dma_buf_count as u32)
            .frames_per_buffer(self.cfg.dma_buf_len as u32);
        // SAFETY: `M5Cardputer::begin` took ownership of I2S0 and the mic pins.
        let driver = unsafe {
            match &self.codec {
                None => I2sDriver::new_pdm_rx(
                    I2S0::steal(),
                    &PdmRxConfig::new(
                        channel,
                        PdmRxClkConfig::from_sample_rate_hz(self.cfg.sample_rate),
                        PdmRxSlotConfig::from_bits_per_sample_and_slot_mode(
                            DataBitWidth::Bits16,
                            SlotMode::Mono,
                        ),
                        PdmRxGpioConfig::new(false),
                    ),
                    AnyIOPin::steal(PIN_WS),
                    AnyIOPin::steal(PIN_DATA_IN),
                ),
                Some(i2c) => {
                    es8311::microphone_enabled(i2c, true);
                    I2sDriver::new_std_rx(
                        I2S0::steal(),
                        &StdConfig::new(
                            channel,
                            StdClkConfig::from_sample_rate_hz(self.cfg.sample_rate),
                            StdSlotConfig::philips_slot_default(
                                DataBitWidth::Bits16,
                                SlotMode::Mono,
                            ),
                            StdGpioConfig::default(),
                        ),
                        AnyIOPin::steal(PIN_BCK),
                        AnyIOPin::steal(PIN_DATA_IN),
                        Option::<AnyIOPin>::None,
                        AnyIOPin::steal(PIN_WS),
                    )
                }
            }
        };
        let mut driver = match driver {
            Ok(d) => d,
            Err(e) => {
                log::error!("Mic: I2S init failed: {e}");
                return false;
            }
        };
        if driver.rx_enable().is_err() {
            return false;
        }
        self.filter = MicFilter::new(self.cfg.magnification, self.cfg.noise_filter_level);
        self.driver = Some(driver);
        true
    }

    pub fn end(&mut self) {
        self.driver = None;
        if let Some(i2c) = &self.codec {
            es8311::microphone_enabled(i2c, false);
        }
    }

    pub fn is_running(&self) -> bool {
        self.driver.is_some()
    }

    pub fn is_enabled(&self) -> bool {
        true
    }

    /// Always 0: `record` returns only when the data is ready.
    pub fn is_recording(&self) -> usize {
        0
    }

    /// Fills `rec_data` with samples taken at `sample_rate`. Blocks until done.
    pub fn record(&mut self, rec_data: &mut [i16], sample_rate: u32) -> bool {
        if sample_rate != self.cfg.sample_rate {
            self.set_sample_rate(sample_rate);
        }
        if !self.begin() {
            return false;
        }
        self.buf.resize(rec_data.len() * 2, 0);
        let Some(driver) = &mut self.driver else {
            return false;
        };
        let mut filled = 0;
        while filled < self.buf.len() {
            match driver.read(&mut self.buf[filled..], BLOCK) {
                Ok(n) => filled += n,
                Err(_) => return false,
            }
        }
        for (s, b) in rec_data.iter_mut().zip(self.buf.chunks_exact(2)) {
            *s = i16::from_le_bytes([b[0], b[1]]);
        }
        self.filter.process(rec_data);
        true
    }
}
