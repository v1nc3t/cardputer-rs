// SPDX-FileCopyrightText: M5Stack
// SPDX-License-Identifier: MIT

#[derive(Clone, Debug)]
pub struct MicFilter {
    offset: i32,
    prev_value: i32,
    pub magnification: u8,
    pub noise_filter_level: u8,
}

impl Default for MicFilter {
    fn default() -> Self {
        Self::new(16, 0)
    }
}

impl MicFilter {
    pub const fn new(magnification: u8, noise_filter_level: u8) -> Self {
        Self {
            offset: 0,
            prev_value: 0,
            magnification,
            noise_filter_level,
        }
    }

    /// Removes the DC offset and applies the noise filter and gain, in place.
    pub fn process(&mut self, data: &mut [i16]) {
        let noise_filter = self.noise_filter_level as i32;
        for sample in data.iter_mut() {
            let value = *sample as i32;
            self.offset -= ((value << 4) + self.offset + 16) >> 5;
            let mut value = value + ((self.offset + 8) >> 4);
            if noise_filter != 0 {
                value = (value * (256 - noise_filter) + self.prev_value * noise_filter + 128) >> 8;
                self.prev_value = value;
            }
            let value = value * self.magnification as i32 / 2;
            *sample = value.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_dc_offset() {
        let mut filter = MicFilter::new(2, 0);
        let mut data = [500i16; 2000];
        filter.process(&mut data);
        assert!(data[1999].abs() <= 1);
    }
}
