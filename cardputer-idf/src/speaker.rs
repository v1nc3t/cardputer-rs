use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cardputer_core::speaker::{Mixer, PlayResult};
use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::AnyIOPin;
use esp_idf_svc::hal::i2s::config::{
    Config, DataBitWidth, SlotMode, StdClkConfig, StdConfig, StdGpioConfig, StdSlotConfig,
};
use esp_idf_svc::hal::i2s::{I2S1, I2sDriver, I2sTx};

pub use cardputer_core::speaker::{DEFAULT_TONE_WAV, RawData, SOUND_CHANNEL_MAX};

use crate::es8311;
use crate::i2c::I2c;

const PIN_BCK: u8 = 41;
const PIN_DATA_OUT: u8 = 42;
const PIN_WS: u8 = 43;

#[derive(Clone, Copy, Debug)]
pub struct SpeakerConfig {
    pub sample_rate: u32,
    pub magnification: u8,
    pub dma_buf_len: usize,
    pub dma_buf_count: usize,
}

impl Default for SpeakerConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48000,
            magnification: 16,
            dma_buf_len: 256,
            dma_buf_count: 8,
        }
    }
}

struct Shared {
    mixer: Mutex<Mixer>,
    wake: Condvar,
    running: AtomicBool,
}

pub struct Speaker {
    cfg: SpeakerConfig,
    shared: Arc<Shared>,
    task: Option<JoinHandle<()>>,
    codec: Option<I2c>,
}

impl Speaker {
    pub(crate) fn new(codec: Option<I2c>) -> Self {
        let cfg = SpeakerConfig::default();
        Self {
            cfg,
            shared: Arc::new(Shared {
                mixer: Mutex::new(Mixer::new(cfg.sample_rate, cfg.magnification)),
                wake: Condvar::new(),
                running: AtomicBool::new(false),
            }),
            task: None,
            codec,
        }
    }

    pub fn config(&self) -> SpeakerConfig {
        self.cfg
    }

    /// Takes effect at the next `begin`.
    pub fn set_config(&mut self, cfg: SpeakerConfig) {
        self.cfg = cfg;
    }

    pub fn begin(&mut self) -> bool {
        if self.is_running() {
            return true;
        }
        if let Some(i2c) = &self.codec {
            es8311::speaker_enabled(i2c, true);
        }
        {
            let mut mixer = self.shared.mixer.lock().unwrap();
            let volume = mixer.get_volume();
            *mixer = Mixer::new(self.cfg.sample_rate, self.cfg.magnification);
            mixer.set_volume(volume);
        }

        let config = StdConfig::new(
            Config::new()
                .auto_clear(true)
                .dma_buffer_count(self.cfg.dma_buf_count as u32)
                .frames_per_buffer(self.cfg.dma_buf_len as u32),
            StdClkConfig::from_sample_rate_hz(self.cfg.sample_rate),
            StdSlotConfig::philips_slot_default(DataBitWidth::Bits16, SlotMode::Mono),
            StdGpioConfig::default(),
        );
        // SAFETY: `M5Cardputer::begin` took ownership of I2S1 and the speaker pins.
        let driver = unsafe {
            I2sDriver::new_std_tx(
                I2S1::steal(),
                &config,
                AnyIOPin::steal(PIN_BCK),
                AnyIOPin::steal(PIN_DATA_OUT),
                Option::<AnyIOPin>::None,
                AnyIOPin::steal(PIN_WS),
            )
        };
        let mut driver = match driver {
            Ok(d) => d,
            Err(e) => {
                log::error!("Speaker: I2S init failed: {e}");
                return false;
            }
        };
        if driver.tx_enable().is_err() {
            return false;
        }

        self.shared.running.store(true, Ordering::Release);
        let shared = self.shared.clone();
        let len = self.cfg.dma_buf_len;
        let task = thread::Builder::new()
            .name("spk_task".into())
            .stack_size(4096)
            .spawn(move || spk_task(shared, driver, len));
        match task {
            Ok(t) => {
                self.task = Some(t);
                true
            }
            Err(_) => {
                self.shared.running.store(false, Ordering::Release);
                false
            }
        }
    }

    pub fn end(&mut self) {
        self.shared.running.store(false, Ordering::Release);
        self.shared.wake.notify_all();
        if let Some(task) = self.task.take() {
            let _ = task.join();
        }
        self.stop();
        if let Some(i2c) = &self.codec {
            es8311::speaker_enabled(i2c, false);
        }
    }

    pub fn is_running(&self) -> bool {
        self.shared.running.load(Ordering::Acquire)
    }

    pub fn is_enabled(&self) -> bool {
        true
    }

    pub fn is_playing(&self) -> bool {
        self.mixer().is_playing()
    }

    pub fn is_playing_channel(&self, channel: u8) -> usize {
        self.mixer().is_playing_channel(channel)
    }

    pub fn get_playing_channels(&self) -> usize {
        self.mixer().get_playing_channels()
    }

    pub fn set_volume(&self, master_volume: u8) {
        self.mixer().set_volume(master_volume);
    }

    pub fn get_volume(&self) -> u8 {
        self.mixer().get_volume()
    }

    pub fn set_all_channel_volume(&self, volume: u8) {
        self.mixer().set_all_channel_volume(volume);
    }

    pub fn set_channel_volume(&self, channel: u8, volume: u8) {
        self.mixer().set_channel_volume(channel, volume);
    }

    pub fn get_channel_volume(&self, channel: u8) -> u8 {
        self.mixer().get_channel_volume(channel)
    }

    pub fn stop(&self) {
        self.mixer().stop();
    }

    pub fn stop_channel(&self, channel: u8) {
        self.mixer().stop_channel(channel);
    }

    /// `duration` is in ms; `u32::MAX` plays until stopped.
    pub fn tone(&mut self, frequency: f32, duration: u32) -> bool {
        self.tone_channel(frequency, duration, -1, true)
    }

    pub fn tone_channel(
        &mut self,
        frequency: f32,
        duration: u32,
        channel: i32,
        stop_current_sound: bool,
    ) -> bool {
        self.play(|m| m.tone(frequency, duration, channel, stop_current_sound))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tone_raw(
        &mut self,
        frequency: f32,
        duration: u32,
        channel: i32,
        stop_current_sound: bool,
        raw_data: impl Into<RawData>,
        stereo: bool,
    ) -> bool {
        let raw_data = raw_data.into();
        self.play(|m| {
            m.tone_raw(
                frequency,
                duration,
                channel,
                stop_current_sound,
                raw_data,
                stereo,
            )
        })
    }

    /// `repeat == 0` plays forever; `channel < 0` picks a free channel.
    pub fn play_raw(
        &mut self,
        raw_data: impl Into<RawData>,
        sample_rate: u32,
        stereo: bool,
        repeat: u32,
        channel: i32,
        stop_current_sound: bool,
    ) -> bool {
        let raw_data = raw_data.into();
        self.play(|m| {
            m.play_raw(
                raw_data,
                sample_rate,
                stereo,
                repeat,
                channel,
                stop_current_sound,
            )
        })
    }

    pub fn play_wav(
        &mut self,
        wav_data: &'static [u8],
        repeat: u32,
        channel: i32,
        stop_current_sound: bool,
    ) -> bool {
        self.play(|m| m.play_wav(wav_data, repeat, channel, stop_current_sound))
    }

    fn mixer(&self) -> std::sync::MutexGuard<'_, Mixer> {
        self.shared.mixer.lock().unwrap()
    }

    fn play(&mut self, mut f: impl FnMut(&mut Mixer) -> PlayResult) -> bool {
        if !self.begin() {
            return false;
        }
        loop {
            let result = f(&mut self.mixer());
            if result != PlayResult::Busy {
                self.shared.wake.notify_all();
                return result == PlayResult::Queued;
            }
            thread::sleep(Duration::from_millis(1));
        }
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.end();
    }
}

fn spk_task(shared: Arc<Shared>, mut driver: I2sDriver<'static, I2sTx>, len: usize) {
    let mut samples = vec![0i16; len];
    let mut bytes = vec![0u8; len * 2];
    loop {
        {
            let mut mixer = shared.mixer.lock().unwrap();
            while shared.running.load(Ordering::Acquire) && !mixer.is_playing() {
                mixer = shared.wake.wait(mixer).unwrap();
            }
            if !shared.running.load(Ordering::Acquire) {
                break;
            }
            mixer.fill(&mut samples);
        }
        for (b, s) in bytes.chunks_exact_mut(2).zip(&samples) {
            b.copy_from_slice(&s.to_le_bytes());
        }
        if driver.write_all(&bytes, BLOCK).is_err() {
            break;
        }
    }
}
