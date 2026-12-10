// SPDX-FileCopyrightText: M5Stack
// SPDX-License-Identifier: MIT

use crate::i2c::I2c;

const ES8311_I2C_ADDR0: u8 = 0x18;

const SPEAKER_ENABLED: &[(u8, u8)] = &[
    (0x00, 0x80),
    (0x01, 0xB5),
    (0x02, 0x18),
    (0x0D, 0x01),
    (0x12, 0x00),
    (0x13, 0x10),
    (0x32, 0xBF),
    (0x37, 0x08),
];

const MIC_ENABLED: &[(u8, u8)] = &[
    (0x00, 0x80),
    (0x01, 0xBA),
    (0x02, 0x18),
    (0x0D, 0x01),
    (0x0E, 0x02),
    (0x14, 0x10),
    (0x17, 0xBF),
    (0x1C, 0x6A),
];

const MIC_DISABLED: &[(u8, u8)] = &[(0x0D, 0xFC), (0x0E, 0x6A), (0x00, 0x00)];

fn bulk_write(i2c: &I2c, data: &[(u8, u8)]) -> bool {
    data.iter()
        .all(|&(reg, value)| i2c.write_register8(ES8311_I2C_ADDR0, reg, value).is_ok())
}

pub(crate) fn speaker_enabled(i2c: &I2c, enabled: bool) -> bool {
    !enabled || bulk_write(i2c, SPEAKER_ENABLED)
}

pub(crate) fn microphone_enabled(i2c: &I2c, enabled: bool) -> bool {
    bulk_write(i2c, if enabled { MIC_ENABLED } else { MIC_DISABLED })
}
