// SPDX-FileCopyrightText: 2025 M5Stack Technology CO LTD
// SPDX-License-Identifier: MIT

use cardputer_core::adafruit_tca8418::TCA8418_DEFAULT_ADDR;
use cardputer_core::button::Button;
use esp_idf_svc::hal::gpio::{
    Gpio3, Gpio4, Gpio5, Gpio6, Gpio7, Gpio12, Gpio13, Gpio14, Gpio15, Gpio21, Gpio39, Gpio40,
    Gpio44, Input, PinDriver, Pull,
};
use esp_idf_svc::hal::ledc::{
    CHANNEL1, CHANNEL2, CHANNEL3, CHANNEL4, CHANNEL5, CHANNEL6, CHANNEL7, TIMER1, TIMER2, TIMER3,
};
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::spi::SPI2;
use esp_idf_svc::hal::uart::{UART1, UART2};
use esp_idf_svc::sys::EspError;

use crate::display::{Display, DisplayPins};
use crate::i2c::I2c;
use crate::keyboard::{
    CardputerKeyboardReader, IoMatrixKeyboardReader, Keyboard, Tca8418KeyboardReader,
};
use crate::mic::Mic;
use crate::power::Power;
use crate::speaker::Speaker;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    M5Cardputer,
    M5CardputerADV,
}

/// The EXT header pins, free on the Cardputer-Adv only (the Cardputer's keyboard uses them).
pub struct ExtPins {
    pub gpio3: Gpio3<'static>,
    pub gpio4: Gpio4<'static>,
    pub gpio5: Gpio5<'static>,
    pub gpio6: Gpio6<'static>,
    pub gpio7: Gpio7<'static>,
    pub gpio13: Gpio13<'static>,
    pub gpio15: Gpio15<'static>,
}

/// Peripherals `M5Cardputer` does not use.
pub struct Rest {
    pub modem: Modem<'static>,
    pub uart1: UART1<'static>,
    pub uart2: UART2<'static>,
    pub spi2: SPI2<'static>,
    pub sd_clk: Gpio40<'static>,
    pub sd_mosi: Gpio14<'static>,
    pub sd_miso: Gpio39<'static>,
    pub sd_cs: Gpio12<'static>,
    pub led: Gpio21<'static>,
    pub ir: Gpio44<'static>,
    pub ledc_timer1: TIMER1<'static>,
    pub ledc_timer2: TIMER2<'static>,
    pub ledc_timer3: TIMER3<'static>,
    pub ledc_channel1: CHANNEL1<'static>,
    pub ledc_channel2: CHANNEL2<'static>,
    pub ledc_channel3: CHANNEL3<'static>,
    pub ledc_channel4: CHANNEL4<'static>,
    pub ledc_channel5: CHANNEL5<'static>,
    pub ledc_channel6: CHANNEL6<'static>,
    pub ledc_channel7: CHANNEL7<'static>,
    pub ext: Option<ExtPins>,
}

pub struct M5Cardputer {
    pub display: Display,
    pub power: Power,
    pub speaker: Speaker,
    pub mic: Mic,
    pub btn_a: Button,
    pub keyboard: Keyboard,
    /// Internal I2C (Cardputer-Adv only: keyboard chip and audio codec).
    pub in_i2c: I2c,
    /// External I2C on the Grove port (G1 SCL, G2 SDA). Call `begin` before use.
    pub ex_i2c: I2c,
    pub rest: Rest,
    board: Board,
    enable_keyboard: bool,
    btn_pin: PinDriver<'static, Input>,
}

impl M5Cardputer {
    pub fn begin(peripherals: Peripherals, enable_keyboard: bool) -> Result<Self, EspError> {
        let Peripherals {
            pins,
            modem,
            uart1,
            uart2,
            spi2,
            spi3,
            adc1,
            ledc,
            ..
        } = peripherals;

        let in_i2c = I2c::new(1, 8, 9);
        let board = if in_i2c.begin().is_ok() && in_i2c.scan_id(TCA8418_DEFAULT_ADDR) {
            Board::M5CardputerADV
        } else {
            in_i2c.release();
            Board::M5Cardputer
        };
        let in_i2c = match board {
            Board::M5CardputerADV => in_i2c,
            Board::M5Cardputer => I2c::new(1, -1, -1),
        };
        let codec = (board == Board::M5CardputerADV).then(|| in_i2c.clone());

        let display = Display::new(
            spi3,
            DisplayPins {
                sclk: pins.gpio36,
                mosi: pins.gpio35,
                cs: pins.gpio37,
                dc: pins.gpio34,
                rst: pins.gpio33,
                backlight: pins.gpio38,
            },
            ledc.timer0,
            ledc.channel0,
        )?;

        let mut keyboard = Keyboard::new();
        if enable_keyboard {
            let reader = match board {
                Board::M5Cardputer => {
                    CardputerKeyboardReader::IoMatrix(IoMatrixKeyboardReader::new()?)
                }
                Board::M5CardputerADV => CardputerKeyboardReader::Tca8418(
                    Tca8418KeyboardReader::new(in_i2c.clone(), -1)?,
                ),
            };
            keyboard.begin(reader);
        }

        let ext = (board == Board::M5CardputerADV).then_some(ExtPins {
            gpio3: pins.gpio3,
            gpio4: pins.gpio4,
            gpio5: pins.gpio5,
            gpio6: pins.gpio6,
            gpio7: pins.gpio7,
            gpio13: pins.gpio13,
            gpio15: pins.gpio15,
        });

        Ok(Self {
            display,
            power: Power::new(adc1, pins.gpio10)?,
            speaker: Speaker::new(codec.clone()),
            mic: Mic::new(codec),
            btn_a: Button::new(),
            keyboard,
            in_i2c,
            ex_i2c: I2c::new(0, 2, 1),
            rest: Rest {
                modem,
                uart1,
                uart2,
                spi2,
                sd_clk: pins.gpio40,
                sd_mosi: pins.gpio14,
                sd_miso: pins.gpio39,
                sd_cs: pins.gpio12,
                led: pins.gpio21,
                ir: pins.gpio44,
                ledc_timer1: ledc.timer1,
                ledc_timer2: ledc.timer2,
                ledc_timer3: ledc.timer3,
                ledc_channel1: ledc.channel1,
                ledc_channel2: ledc.channel2,
                ledc_channel3: ledc.channel3,
                ledc_channel4: ledc.channel4,
                ledc_channel5: ledc.channel5,
                ledc_channel6: ledc.channel6,
                ledc_channel7: ledc.channel7,
                ext,
            },
            board,
            enable_keyboard,
            btn_pin: PinDriver::input(pins.gpio0, Pull::Up)?,
        })
    }

    pub fn update(&mut self) {
        self.btn_a.set_raw_state(millis(), self.btn_pin.is_low());
        if self.enable_keyboard {
            self.keyboard.update_key_list();
            self.keyboard.update_keys_state();
        }
    }

    pub fn get_board(&self) -> Board {
        self.board
    }
}

pub fn millis() -> u32 {
    (unsafe { esp_idf_svc::sys::esp_timer_get_time() } / 1000) as u32
}
