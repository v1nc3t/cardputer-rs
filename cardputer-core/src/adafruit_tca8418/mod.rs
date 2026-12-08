// SPDX-FileCopyrightText: 2025 M5Stack Technology CO LTD
// SPDX-License-Identifier: MIT

pub mod registers;

use embedded_hal::i2c::I2c;
use registers::*;

pub const TCA8418_DEFAULT_ADDR: u8 = 0x34;

pub const TCA8418_ROW0: u8 = 0;
pub const TCA8418_ROW7: u8 = 7;
pub const TCA8418_COL0: u8 = 8;
pub const TCA8418_COL9: u8 = 17;

pub const TCA8418_LOW: u8 = 0;
pub const TCA8418_HIGH: u8 = 1;

pub const TCA8418_INPUT: u8 = 0;
pub const TCA8418_OUTPUT: u8 = 1;
pub const TCA8418_INPUT_PULLUP: u8 = 2;

pub const TCA8418_RISING: u8 = 0;
pub const TCA8418_FALLING: u8 = 1;

pub struct AdafruitTca8418<I2C> {
    i2c: I2C,
    i2c_addr: u8,
}

impl<I2C: I2c> AdafruitTca8418<I2C> {
    pub fn new(i2c: I2C, i2c_addr: u8) -> Self {
        Self { i2c, i2c_addr }
    }

    pub fn release(self) -> I2C {
        self.i2c
    }

    pub fn begin(&mut self) -> Result<(), I2C::Error> {
        for reg in [
            TCA8418_REG_GPIO_DIR_1,
            TCA8418_REG_GPIO_DIR_2,
            TCA8418_REG_GPIO_DIR_3,
        ] {
            self.write_register8(reg, 0x00)?;
        }
        for reg in [
            TCA8418_REG_GPI_EM_1,
            TCA8418_REG_GPI_EM_2,
            TCA8418_REG_GPI_EM_3,
        ] {
            self.write_register8(reg, 0xFF)?;
        }
        for reg in [
            TCA8418_REG_GPIO_INT_LVL_1,
            TCA8418_REG_GPIO_INT_LVL_2,
            TCA8418_REG_GPIO_INT_LVL_3,
        ] {
            self.write_register8(reg, 0x00)?;
        }
        for reg in [
            TCA8418_REG_GPIO_INT_EN_1,
            TCA8418_REG_GPIO_INT_EN_2,
            TCA8418_REG_GPIO_INT_EN_3,
        ] {
            self.write_register8(reg, 0xFF)?;
        }
        Ok(())
    }

    pub fn matrix(&mut self, rows: u8, columns: u8) -> Result<bool, I2C::Error> {
        if rows > 8 || columns > 10 {
            return Ok(false);
        }
        if rows != 0 && columns != 0 {
            let mask = |n: u8| ((1u16 << n) - 1) as u8;
            self.write_register8(TCA8418_REG_KP_GPIO_1, mask(rows))?;
            self.write_register8(TCA8418_REG_KP_GPIO_2, mask(columns.min(8)))?;
            if columns > 8 {
                let mask = if columns == 9 { 0x01 } else { 0x03 };
                self.write_register8(TCA8418_REG_KP_GPIO_3, mask)?;
            }
        }
        Ok(true)
    }

    pub fn available(&mut self) -> Result<u8, I2C::Error> {
        Ok(self.read_register8(TCA8418_REG_KEY_LCK_EC)? & 0x0F)
    }

    pub fn get_event(&mut self) -> Result<u8, I2C::Error> {
        self.read_register8(TCA8418_REG_KEY_EVENT_A)
    }

    pub fn flush(&mut self) -> Result<u8, I2C::Error> {
        let mut count = 0u8;
        while self.get_event()? != 0 {
            count = count.wrapping_add(1);
        }
        self.read_register8(TCA8418_REG_GPIO_INT_STAT_1)?;
        self.read_register8(TCA8418_REG_GPIO_INT_STAT_2)?;
        self.read_register8(TCA8418_REG_GPIO_INT_STAT_3)?;
        self.write_register8(TCA8418_REG_INT_STAT, 3)?;
        Ok(count)
    }

    pub fn digital_read(&mut self, pinnum: u8) -> Result<u8, I2C::Error> {
        if pinnum > TCA8418_COL9 {
            return Ok(0xFF);
        }
        let value = self.read_register8(TCA8418_REG_GPIO_DAT_STAT_1 + pinnum / 8)?;
        Ok(if value & (1 << (pinnum % 8)) != 0 {
            TCA8418_HIGH
        } else {
            TCA8418_LOW
        })
    }

    pub fn digital_write(&mut self, pinnum: u8, level: u8) -> Result<bool, I2C::Error> {
        if pinnum > TCA8418_COL9 {
            return Ok(false);
        }
        let reg = TCA8418_REG_GPIO_DAT_OUT_1 + pinnum / 8;
        let mask = 1 << (pinnum % 8);
        let value = self.read_register8(reg)?;
        let value = if level == TCA8418_LOW {
            value & !mask
        } else {
            value | mask
        };
        self.write_register8(reg, value)?;
        Ok(true)
    }

    pub fn pin_mode(&mut self, pinnum: u8, mode: u8) -> Result<bool, I2C::Error> {
        if pinnum > TCA8418_COL9 {
            return Ok(false);
        }
        let idx = pinnum / 8;
        let mask = 1 << (pinnum % 8);

        let reg = TCA8418_REG_GPIO_DIR_1 + idx;
        let value = self.read_register8(reg)?;
        let value = if mode == TCA8418_OUTPUT {
            value | mask
        } else {
            value & !mask
        };
        self.write_register8(reg, value)?;

        let reg = TCA8418_REG_GPIO_PULL_1 + idx;
        let value = self.read_register8(reg)?;
        let value = if mode == TCA8418_INPUT_PULLUP {
            value & !mask
        } else {
            value | mask
        };
        self.write_register8(reg, value)?;
        Ok(true)
    }

    pub fn pin_irq_mode(&mut self, pinnum: u8, mode: u8) -> Result<bool, I2C::Error> {
        if pinnum > TCA8418_COL9 || (mode != TCA8418_RISING && mode != TCA8418_FALLING) {
            return Ok(false);
        }
        let idx = pinnum / 8;
        let mask = 1 << (pinnum % 8);

        let reg = TCA8418_REG_GPIO_INT_LVL_1 + idx;
        let value = self.read_register8(reg)?;
        let value = if mode == TCA8418_RISING {
            value | mask
        } else {
            value & !mask
        };
        self.write_register8(reg, value)?;

        let reg = TCA8418_REG_GPIO_INT_EN_1 + idx;
        let value = self.read_register8(reg)?;
        self.write_register8(reg, value | mask)?;
        Ok(true)
    }

    pub fn enable_interrupts(&mut self) -> Result<(), I2C::Error> {
        self.update_cfg(TCA8418_REG_CFG_GPI_IEN | TCA8418_REG_CFG_KE_IEN, true)
    }

    pub fn disable_interrupts(&mut self) -> Result<(), I2C::Error> {
        self.update_cfg(TCA8418_REG_CFG_GPI_IEN | TCA8418_REG_CFG_KE_IEN, false)
    }

    pub fn enable_matrix_overflow(&mut self) -> Result<(), I2C::Error> {
        self.update_cfg(TCA8418_REG_CFG_OVR_FLOW_M, true)
    }

    pub fn disable_matrix_overflow(&mut self) -> Result<(), I2C::Error> {
        self.update_cfg(TCA8418_REG_CFG_OVR_FLOW_M, false)
    }

    pub fn enable_debounce(&mut self) -> Result<(), I2C::Error> {
        self.write_debounce(0x00)
    }

    pub fn disable_debounce(&mut self) -> Result<(), I2C::Error> {
        self.write_debounce(0xFF)
    }

    pub fn read_register8(&mut self, reg: u8) -> Result<u8, I2C::Error> {
        let mut buf = [0u8];
        self.i2c.write_read(self.i2c_addr, &[reg], &mut buf)?;
        Ok(buf[0])
    }

    pub fn write_register8(&mut self, reg: u8, value: u8) -> Result<(), I2C::Error> {
        self.i2c.write(self.i2c_addr, &[reg, value])
    }

    fn update_cfg(&mut self, bits: u8, set: bool) -> Result<(), I2C::Error> {
        let value = self.read_register8(TCA8418_REG_CFG)?;
        let value = if set { value | bits } else { value & !bits };
        self.write_register8(TCA8418_REG_CFG, value)
    }

    fn write_debounce(&mut self, value: u8) -> Result<(), I2C::Error> {
        self.write_register8(TCA8418_REG_DEBOUNCE_DIS_1, value)?;
        self.write_register8(TCA8418_REG_DEBOUNCE_DIS_2, value)?;
        self.write_register8(TCA8418_REG_DEBOUNCE_DIS_3, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::convert::Infallible;
    use embedded_hal::i2c::{ErrorType, Operation};

    struct FakeBus([u8; 0x30]);

    impl ErrorType for FakeBus {
        type Error = Infallible;
    }

    impl I2c for FakeBus {
        fn transaction(&mut self, _: u8, ops: &mut [Operation<'_>]) -> Result<(), Infallible> {
            let mut reg = 0;
            for op in ops {
                match op {
                    Operation::Write([r]) => reg = *r as usize,
                    Operation::Write([r, v]) => self.0[*r as usize] = *v,
                    Operation::Read(buf) => buf[0] = self.0[reg],
                    _ => unreachable!(),
                }
            }
            Ok(())
        }
    }

    #[test]
    fn matrix_and_interrupts() {
        let mut tca = AdafruitTca8418::new(FakeBus([0; 0x30]), TCA8418_DEFAULT_ADDR);
        assert!(tca.matrix(7, 8).unwrap());
        tca.enable_interrupts().unwrap();
        let bus = tca.release();
        assert_eq!(bus.0[TCA8418_REG_KP_GPIO_1 as usize], 0x7F);
        assert_eq!(bus.0[TCA8418_REG_KP_GPIO_2 as usize], 0xFF);
        assert_eq!(bus.0[TCA8418_REG_CFG as usize], 0x03);
    }
}
