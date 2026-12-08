// SPDX-FileCopyrightText: M5Stack
// SPDX-License-Identifier: MIT

pub const ADC_RATIO: f32 = 2.0;

pub fn battery_voltage_from_adc(adc_mv: u16) -> i16 {
    (adc_mv as f32 * ADC_RATIO) as i16
}

pub fn battery_level_from_voltage(mv: f32) -> i32 {
    let level = ((mv - 3300.0) * 100.0 / (4150 - 3350) as f32) as i32;
    level.clamp(0, 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level() {
        assert_eq!(battery_level_from_voltage(3000.0), 0);
        assert_eq!(battery_level_from_voltage(3700.0), 50);
        assert_eq!(battery_level_from_voltage(4200.0), 100);
        assert_eq!(battery_voltage_from_adc(1900), 3800);
    }
}
