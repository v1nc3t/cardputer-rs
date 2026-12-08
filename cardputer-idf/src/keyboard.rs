// SPDX-FileCopyrightText: 2025 M5Stack Technology CO LTD
// SPDX-License-Identifier: MIT

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cardputer_core::adafruit_tca8418::registers::TCA8418_REG_INT_STAT;
use cardputer_core::adafruit_tca8418::{AdafruitTca8418, TCA8418_DEFAULT_ADDR};
use esp_idf_svc::hal::gpio::{AnyIOPin, Input, InterruptType, Output, PinDriver, Pull};
use esp_idf_svc::sys::EspError;

pub use cardputer_core::keyboard::*;

use crate::i2c::I2c;

pub type Keyboard = cardputer_core::keyboard::Keyboard<CardputerKeyboardReader>;

pub struct IoMatrixKeyboardReader {
    outputs: [PinDriver<'static, Output>; 3],
    inputs: [PinDriver<'static, Input>; 7],
    key_list: KeyList,
}

impl IoMatrixKeyboardReader {
    pub(crate) fn new() -> Result<Self, EspError> {
        // SAFETY: `M5Cardputer::begin` took ownership of the keyboard pins.
        let output = |pin: i32| PinDriver::output(unsafe { AnyIOPin::steal(pin as u8) });
        let input = |pin: i32| PinDriver::input(unsafe { AnyIOPin::steal(pin as u8) }, Pull::Up);
        let [o0, o1, o2] = io_matrix::OUTPUT_LIST;
        let [i0, i1, i2, i3, i4, i5, i6] = io_matrix::INPUT_LIST;
        Ok(Self {
            outputs: [output(o0)?, output(o1)?, output(o2)?],
            inputs: [
                input(i0)?,
                input(i1)?,
                input(i2)?,
                input(i3)?,
                input(i4)?,
                input(i5)?,
                input(i6)?,
            ],
            key_list: KeyList::new(),
        })
    }

    fn set_output(&mut self, output: u8) {
        for (i, pin) in self.outputs.iter_mut().enumerate() {
            let _ = if output & (1 << i) != 0 {
                pin.set_high()
            } else {
                pin.set_low()
            };
        }
    }

    fn get_input(&self) -> u8 {
        self.inputs
            .iter()
            .enumerate()
            .fold(0, |acc, (i, pin)| acc | ((pin.is_low() as u8) << i))
    }
}

impl KeyboardReader for IoMatrixKeyboardReader {
    fn begin(&mut self) {
        self.set_output(0);
    }

    fn update(&mut self) {
        self.key_list.clear();
        for i in 0..8 {
            self.set_output(i);
            let input_value = self.get_input();
            if input_value != 0 {
                io_matrix::decode(i, input_value, &mut self.key_list);
            }
        }
    }

    fn key_list(&self) -> &[Point2D] {
        &self.key_list
    }
}

pub struct Tca8418KeyboardReader {
    tca8418: AdafruitTca8418<I2c>,
    isr_flag: Arc<AtomicBool>,
    interrupt: PinDriver<'static, Input>,
    key_list: KeyList,
}

impl Tca8418KeyboardReader {
    pub(crate) fn new(i2c: I2c, interrupt_pin: i32) -> Result<Self, EspError> {
        let interrupt_pin = if interrupt_pin < 0 {
            tca8418::DEFAULT_TCA8418_INT_PIN
        } else {
            interrupt_pin
        };
        // SAFETY: `M5Cardputer::begin` took ownership of the interrupt pin.
        let mut interrupt =
            PinDriver::input(unsafe { AnyIOPin::steal(interrupt_pin as u8) }, Pull::Up)?;
        interrupt.set_interrupt_type(InterruptType::AnyEdge)?;
        let isr_flag = Arc::new(AtomicBool::new(false));
        let flag = isr_flag.clone();
        // SAFETY: the callback only sets an atomic flag.
        unsafe { interrupt.subscribe(move || flag.store(true, Ordering::Release))? };
        Ok(Self {
            tca8418: AdafruitTca8418::new(i2c, TCA8418_DEFAULT_ADDR),
            isr_flag,
            interrupt,
            key_list: KeyList::new(),
        })
    }
}

impl KeyboardReader for Tca8418KeyboardReader {
    fn begin(&mut self) {
        if self.tca8418.begin().is_err() {
            log::error!("TCA8418KeyboardReader: Failed to initialize TCA8418");
            return;
        }
        let _ = self.tca8418.matrix(7, 8);
        let _ = self.tca8418.flush();
        let _ = self.interrupt.enable_interrupt();
        let _ = self.tca8418.enable_interrupts();
    }

    fn update(&mut self) {
        if !self.isr_flag.load(Ordering::Acquire) {
            return;
        }
        let event = self.tca8418.get_event();
        let _ = self.tca8418.write_register8(TCA8418_REG_INT_STAT, 1);
        let intstat = self
            .tca8418
            .read_register8(TCA8418_REG_INT_STAT)
            .unwrap_or(0);
        if intstat & 0x01 == 0 {
            self.isr_flag.store(false, Ordering::Release);
        }
        let _ = self.interrupt.enable_interrupt();

        if let Some(mut key) = event.ok().and_then(tca8418::get_key_event_raw) {
            tca8418::remap(&mut key);
            tca8418::update_key_list(&key, &mut self.key_list);
        }
    }

    fn key_list(&self) -> &[Point2D] {
        &self.key_list
    }
}

pub enum CardputerKeyboardReader {
    IoMatrix(IoMatrixKeyboardReader),
    Tca8418(Tca8418KeyboardReader),
}

impl KeyboardReader for CardputerKeyboardReader {
    fn begin(&mut self) {
        match self {
            Self::IoMatrix(r) => r.begin(),
            Self::Tca8418(r) => r.begin(),
        }
    }

    fn update(&mut self) {
        match self {
            Self::IoMatrix(r) => r.update(),
            Self::Tca8418(r) => r.update(),
        }
    }

    fn key_list(&self) -> &[Point2D] {
        match self {
            Self::IoMatrix(r) => r.key_list(),
            Self::Tca8418(r) => r.key_list(),
        }
    }
}
