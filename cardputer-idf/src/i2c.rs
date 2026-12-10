use std::sync::{Arc, Mutex};

use esp_idf_svc::hal::delay::TickType;
use esp_idf_svc::hal::gpio::AnyIOPin;
use esp_idf_svc::hal::i2c::{I2C0, I2C1, I2cConfig, I2cDriver, I2cError};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys::EspError;

const TIMEOUT_MS: u64 = 50;

/// An I2C bus that can be shared: clones use the same bus.
#[derive(Clone)]
pub struct I2c {
    port: u8,
    sda: i32,
    scl: i32,
    driver: Arc<Mutex<Option<I2cDriver<'static>>>>,
}

impl I2c {
    pub(crate) fn new(port: u8, sda: i32, scl: i32) -> Self {
        Self {
            port,
            sda,
            scl,
            driver: Arc::new(Mutex::new(None)),
        }
    }

    pub fn begin(&self) -> Result<(), EspError> {
        self.begin_with_freq(400_000)
    }

    pub fn begin_with_freq(&self, freq: u32) -> Result<(), EspError> {
        let mut driver = self.driver.lock().unwrap();
        if self.sda < 0 || self.scl < 0 {
            return Err(EspError::from_infallible::<
                { esp_idf_svc::sys::ESP_ERR_NOT_SUPPORTED },
            >());
        }
        *driver = None;
        let config = I2cConfig::new()
            .baudrate(Hertz(freq))
            .sda_enable_pullup(true)
            .scl_enable_pullup(true);
        // SAFETY: `M5Cardputer::begin` took ownership of this port and these pins.
        let (sda, scl) = unsafe {
            (
                AnyIOPin::steal(self.sda as u8),
                AnyIOPin::steal(self.scl as u8),
            )
        };
        let new = if self.port == 0 {
            I2cDriver::new(unsafe { I2C0::steal() }, sda, scl, &config)?
        } else {
            I2cDriver::new(unsafe { I2C1::steal() }, sda, scl, &config)?
        };
        *driver = Some(new);
        Ok(())
    }

    pub fn release(&self) {
        *self.driver.lock().unwrap() = None;
    }

    pub fn is_enabled(&self) -> bool {
        self.driver.lock().unwrap().is_some()
    }

    pub fn get_port(&self) -> u8 {
        self.port
    }

    pub fn get_sda(&self) -> i32 {
        self.sda
    }

    pub fn get_scl(&self) -> i32 {
        self.scl
    }

    pub fn write(&self, addr: u8, data: &[u8]) -> Result<(), EspError> {
        self.with(|d| d.write(addr, data, TickType::new_millis(TIMEOUT_MS).into()))
    }

    pub fn read(&self, addr: u8, data: &mut [u8]) -> Result<(), EspError> {
        self.with(|d| d.read(addr, data, TickType::new_millis(TIMEOUT_MS).into()))
    }

    pub fn write_register(&self, addr: u8, reg: u8, data: &[u8]) -> Result<(), EspError> {
        let mut buf = Vec::with_capacity(data.len() + 1);
        buf.push(reg);
        buf.extend_from_slice(data);
        self.write(addr, &buf)
    }

    pub fn read_register(&self, addr: u8, reg: u8, data: &mut [u8]) -> Result<(), EspError> {
        self.with(|d| d.write_read(addr, &[reg], data, TickType::new_millis(TIMEOUT_MS).into()))
    }

    pub fn write_register8(&self, addr: u8, reg: u8, value: u8) -> Result<(), EspError> {
        self.write(addr, &[reg, value])
    }

    pub fn read_register8(&self, addr: u8, reg: u8) -> Result<u8, EspError> {
        let mut buf = [0u8];
        self.read_register(addr, reg, &mut buf)?;
        Ok(buf[0])
    }

    pub fn bit_on(&self, addr: u8, reg: u8, data: u8) -> Result<(), EspError> {
        let value = self.read_register8(addr, reg)?;
        self.write_register8(addr, reg, value | data)
    }

    pub fn bit_off(&self, addr: u8, reg: u8, data: u8) -> Result<(), EspError> {
        let value = self.read_register8(addr, reg)?;
        self.write_register8(addr, reg, value & !data)
    }

    pub fn scan_id(&self, addr: u8) -> bool {
        self.write(addr, &[]).is_ok()
    }

    pub fn scan_id_all(&self) -> [bool; 0x80] {
        let mut result = [false; 0x80];
        for (addr, found) in result.iter_mut().enumerate().skip(8).take(0x70) {
            *found = self.scan_id(addr as u8);
        }
        result
    }

    fn with<T>(
        &self,
        f: impl FnOnce(&mut I2cDriver<'static>) -> Result<T, EspError>,
    ) -> Result<T, EspError> {
        match self.driver.lock().unwrap().as_mut() {
            Some(d) => f(d),
            None => Err(EspError::from_infallible::<
                { esp_idf_svc::sys::ESP_ERR_INVALID_STATE },
            >()),
        }
    }
}

impl embedded_hal::i2c::ErrorType for I2c {
    type Error = I2cError;
}

impl embedded_hal::i2c::I2c for I2c {
    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [embedded_hal::i2c::Operation<'_>],
    ) -> Result<(), Self::Error> {
        let mut driver = self.driver.lock().unwrap();
        match driver.as_mut() {
            Some(d) => embedded_hal::i2c::I2c::transaction(d, address, operations),
            None => Err(I2cError::other(EspError::from_infallible::<
                { esp_idf_svc::sys::ESP_ERR_INVALID_STATE },
            >())),
        }
    }
}
