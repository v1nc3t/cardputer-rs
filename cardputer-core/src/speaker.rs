// SPDX-FileCopyrightText: M5Stack
// SPDX-License-Identifier: MIT

pub const SOUND_CHANNEL_MAX: usize = 8;

pub const DEFAULT_TONE_WAV: [u8; 16] = [
    177, 219, 246, 255, 246, 219, 177, 128, 79, 37, 10, 1, 10, 37, 79, 128,
];

#[derive(Clone, Copy, Debug)]
pub enum RawData {
    I8(&'static [i8]),
    U8(&'static [u8]),
    I16(&'static [i16]),
}

impl RawData {
    fn len(&self) -> usize {
        match self {
            RawData::I8(d) => d.len(),
            RawData::U8(d) => d.len(),
            RawData::I16(d) => d.len(),
        }
    }

    fn sample(&self, i: usize) -> i32 {
        match self {
            RawData::I8(d) => (d[i] as i32) << 8,
            RawData::U8(d) => (d[i] as i32 - 128) << 8,
            RawData::I16(d) => d[i] as i32,
        }
    }

    fn same_data(&self, other: &RawData) -> bool {
        match (self, other) {
            (RawData::I8(a), RawData::I8(b)) => core::ptr::eq(*a, *b),
            (RawData::U8(a), RawData::U8(b)) => core::ptr::eq(*a, *b),
            (RawData::I16(a), RawData::I16(b)) => core::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

macro_rules! raw_data_from {
    ($t:ty, $variant:ident) => {
        impl From<&'static [$t]> for RawData {
            fn from(d: &'static [$t]) -> Self {
                RawData::$variant(d)
            }
        }
        impl<const N: usize> From<&'static [$t; N]> for RawData {
            fn from(d: &'static [$t; N]) -> Self {
                RawData::$variant(d)
            }
        }
    };
}
raw_data_from!(i8, I8);
raw_data_from!(u8, U8);
raw_data_from!(i16, I16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayResult {
    Queued,
    Busy,
    Invalid,
}

#[derive(Clone, Copy, Debug)]
struct WavInfo {
    data: RawData,
    sample_rate: f32,
    stereo: bool,
    repeat: u32,
}

impl WavInfo {
    fn frames(&self) -> usize {
        self.data.len() >> self.stereo as usize
    }

    fn frame(&self, i: usize) -> i32 {
        if self.stereo {
            (self.data.sample(i * 2) + self.data.sample(i * 2 + 1)) / 2
        } else {
            self.data.sample(i)
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ChannelInfo {
    current: Option<WavInfo>,
    next: Option<WavInfo>,
    index: u64,
    volume: u8,
}

impl ChannelInfo {
    const fn new() -> Self {
        Self {
            current: None,
            next: None,
            index: 0,
            volume: 255,
        }
    }

    fn queued(&self) -> usize {
        self.current.is_some() as usize + self.next.is_some() as usize
    }

    fn mix(&mut self, output_rate: u32) -> i32 {
        loop {
            let Some(wav) = &mut self.current else {
                return 0;
            };
            let frames = wav.frames() as u64;
            let idx = self.index >> 32;
            if idx >= frames {
                if wav.repeat != u32::MAX {
                    wav.repeat -= 1;
                }
                if wav.repeat == 0 {
                    self.current = self.next.take();
                    self.index = 0;
                } else {
                    self.index -= frames << 32;
                }
                continue;
            }
            let idx = idx as usize;
            let frac = (self.index & 0xFFFF_FFFF) as i64;
            let s0 = wav.frame(idx);
            let s1 = if idx + 1 < frames as usize {
                wav.frame(idx + 1)
            } else if wav.repeat != 1 {
                wav.frame(0)
            } else {
                s0
            };
            let sample = s0 + (((s1 - s0) as i64 * frac) >> 32) as i32;
            self.index +=
                ((wav.sample_rate as f64 / output_rate as f64) * (1u64 << 32) as f64) as u64;
            return sample * self.volume as i32 / 255;
        }
    }
}

pub struct Mixer {
    ch_info: [ChannelInfo; SOUND_CHANNEL_MAX],
    master_volume: u8,
    magnification: u8,
    sample_rate: u32,
}

impl Mixer {
    pub const fn new(sample_rate: u32, magnification: u8) -> Self {
        Self {
            ch_info: [ChannelInfo::new(); SOUND_CHANNEL_MAX],
            master_volume: 64,
            magnification,
            sample_rate,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn set_volume(&mut self, master_volume: u8) {
        self.master_volume = master_volume;
    }

    pub fn get_volume(&self) -> u8 {
        self.master_volume
    }

    pub fn set_all_channel_volume(&mut self, volume: u8) {
        for ch in &mut self.ch_info {
            ch.volume = volume;
        }
    }

    pub fn set_channel_volume(&mut self, channel: u8, volume: u8) {
        if let Some(ch) = self.ch_info.get_mut(channel as usize) {
            ch.volume = volume;
        }
    }

    pub fn get_channel_volume(&self, channel: u8) -> u8 {
        self.ch_info.get(channel as usize).map_or(0, |ch| ch.volume)
    }

    pub fn is_playing(&self) -> bool {
        self.ch_info.iter().any(|ch| ch.current.is_some())
    }

    pub fn is_playing_channel(&self, channel: u8) -> usize {
        self.ch_info
            .get(channel as usize)
            .map_or(0, |ch| ch.queued())
    }

    pub fn get_playing_channels(&self) -> usize {
        self.ch_info
            .iter()
            .filter(|ch| ch.current.is_some())
            .count()
    }

    pub fn stop(&mut self) {
        for ch in &mut self.ch_info {
            *ch = ChannelInfo {
                volume: ch.volume,
                ..ChannelInfo::new()
            };
        }
    }

    pub fn stop_channel(&mut self, channel: u8) {
        if let Some(ch) = self.ch_info.get_mut(channel as usize) {
            *ch = ChannelInfo {
                volume: ch.volume,
                ..ChannelInfo::new()
            };
        }
    }

    pub fn tone(
        &mut self,
        frequency: f32,
        duration: u32,
        channel: i32,
        stop_current_sound: bool,
    ) -> PlayResult {
        self.tone_raw(
            frequency,
            duration,
            channel,
            stop_current_sound,
            RawData::U8(&DEFAULT_TONE_WAV),
            false,
        )
    }

    pub fn tone_raw(
        &mut self,
        frequency: f32,
        duration: u32,
        channel: i32,
        stop_current_sound: bool,
        raw_data: RawData,
        stereo: bool,
    ) -> PlayResult {
        let repeat = if duration != u32::MAX {
            (duration as f32 * frequency / 1000.0) as u32
        } else {
            0
        };
        let sample_rate = frequency * (raw_data.len() >> stereo as usize) as f32;
        self.queue(
            raw_data,
            sample_rate,
            stereo,
            repeat,
            channel,
            stop_current_sound,
            true,
        )
    }

    pub fn play_raw(
        &mut self,
        raw_data: impl Into<RawData>,
        sample_rate: u32,
        stereo: bool,
        repeat: u32,
        channel: i32,
        stop_current_sound: bool,
    ) -> PlayResult {
        self.queue(
            raw_data.into(),
            sample_rate as f32,
            stereo,
            repeat,
            channel,
            stop_current_sound,
            false,
        )
    }

    pub fn play_wav(
        &mut self,
        wav_data: &'static [u8],
        repeat: u32,
        channel: i32,
        stop_current_sound: bool,
    ) -> PlayResult {
        match parse_wav(wav_data) {
            Some((data, sample_rate, stereo)) => self.queue(
                data,
                sample_rate as f32,
                stereo,
                repeat,
                channel,
                stop_current_sound,
                false,
            ),
            None => PlayResult::Invalid,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn queue(
        &mut self,
        data: RawData,
        sample_rate: f32,
        stereo: bool,
        repeat: u32,
        channel: i32,
        stop_current_sound: bool,
        no_clear_index: bool,
    ) -> PlayResult {
        if data.len() == 0 || sample_rate <= 0.0 {
            return PlayResult::Invalid;
        }
        let wav = WavInfo {
            data,
            sample_rate,
            stereo,
            repeat: if repeat == 0 { u32::MAX } else { repeat },
        };
        let ch = if (0..SOUND_CHANNEL_MAX as i32).contains(&channel) {
            channel as usize
        } else {
            match (0..SOUND_CHANNEL_MAX)
                .rev()
                .find(|&c| self.ch_info[c].current.is_none())
            {
                Some(c) => c,
                None => return PlayResult::Invalid,
            }
        };
        let info = &mut self.ch_info[ch];
        if stop_current_sound || info.current.is_none() {
            let keep = no_clear_index
                && info
                    .current
                    .is_some_and(|cur| cur.data.same_data(&wav.data));
            if !keep {
                info.index = 0;
            }
            info.current = Some(wav);
            info.next = None;
        } else if info.next.is_none() {
            info.next = Some(wav);
        } else {
            return PlayResult::Busy;
        }
        PlayResult::Queued
    }

    pub fn fill(&mut self, out: &mut [i16]) {
        let gain =
            self.master_volume as i64 * self.master_volume as i64 * self.magnification as i64;
        for sample in out.iter_mut() {
            let mut acc: i64 = 0;
            for ch in &mut self.ch_info {
                acc += ch.mix(self.sample_rate) as i64;
            }
            let v = (acc * gain) >> 16;
            *sample = v.clamp(i16::MIN as i64, i16::MAX as i64) as i16;
        }
    }
}

fn parse_wav(wav: &'static [u8]) -> Option<(RawData, u32, bool)> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }
    let u16_at = |i: usize| u16::from_le_bytes([wav[i], wav[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([wav[i], wav[i + 1], wav[i + 2], wav[i + 3]]);
    let mut fmt = None;
    let mut pos = 12;
    while pos + 8 <= wav.len() {
        let size = u32_at(pos + 4) as usize;
        let body = pos + 8;
        let end = (body + size).min(wav.len());
        match &wav[pos..pos + 4] {
            b"fmt " if end - body >= 16 => {
                fmt = Some((
                    u16_at(body),
                    u16_at(body + 2),
                    u32_at(body + 4),
                    u16_at(body + 14),
                ));
            }
            b"data" => {
                let (format, channels, sample_rate, bits) = fmt?;
                if format != 1 || !(1..=2).contains(&channels) {
                    return None;
                }
                let data = &wav[body..end];
                let raw = match bits {
                    8 => RawData::U8(data),
                    16 => {
                        // SAFETY: every bit pattern is a valid i16.
                        let (head, samples, _) = unsafe { data.align_to::<i16>() };
                        if !head.is_empty() {
                            return None;
                        }
                        RawData::I16(samples)
                    }
                    _ => return None,
                };
                return Some((raw, sample_rate, channels == 2));
            }
            _ => {}
        }
        pos = end + (size & 1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    static SQUARE: [i16; 4] = [1000, 1000, -1000, -1000];

    #[test]
    fn plays_and_stops() {
        let mut mixer = Mixer::new(48000, 16);
        assert_eq!(
            mixer.play_raw(&SQUARE, 48000, false, 2, -1, false),
            PlayResult::Queued
        );
        assert_eq!(mixer.is_playing_channel(7), 1);
        let mut out = [0i16; 10];
        mixer.fill(&mut out);
        assert_eq!(out[0], 1000);
        assert_eq!(out[2], -1000);
        assert_eq!(out[8], 0);
        assert!(!mixer.is_playing());
    }

    #[test]
    fn queue_and_busy() {
        let mut mixer = Mixer::new(48000, 16);
        assert_eq!(
            mixer.play_raw(&SQUARE, 48000, false, 1, 0, false),
            PlayResult::Queued
        );
        assert_eq!(
            mixer.play_raw(&SQUARE, 48000, false, 1, 0, false),
            PlayResult::Queued
        );
        assert_eq!(
            mixer.play_raw(&SQUARE, 48000, false, 1, 0, false),
            PlayResult::Busy
        );
        assert_eq!(mixer.is_playing_channel(0), 2);
        mixer.stop();
        assert!(!mixer.is_playing());
    }

    #[test]
    fn plays_wav() {
        static WAV: [u8; 48] = *b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x04\0\0\0\x80\xff\x80\x00";
        let mut mixer = Mixer::new(8000, 16);
        assert_eq!(mixer.play_wav(&WAV, 1, 0, false), PlayResult::Queued);
        assert_eq!(mixer.play_wav(&WAV[..20], 1, 1, false), PlayResult::Invalid);
        let mut out = [0i16; 4];
        mixer.fill(&mut out);
        assert_eq!(out, [0, 32512, 0, -32768]);
    }

    #[test]
    fn tone_has_duration() {
        let mut mixer = Mixer::new(48000, 16);
        mixer.tone(1000.0, 10, -1, true);
        let mut out = [0i16; 500];
        mixer.fill(&mut out);
        assert!(!mixer.is_playing());
        assert!(out.iter().any(|&s| s > 10000));
    }
}
