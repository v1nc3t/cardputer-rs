use cardputer_core::power;
use esp_idf_svc::hal::adc::attenuation::DB_12;
use esp_idf_svc::hal::adc::oneshot::config::{AdcChannelConfig, Calibration};
use esp_idf_svc::hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::adc::{ADC1, ADCCH9, ADCU1};
use esp_idf_svc::hal::gpio::Gpio10;
use esp_idf_svc::sys::EspError;

type BatteryAdc = AdcChannelDriver<'static, ADCCH9<ADCU1>, AdcDriver<'static, ADCU1>>;

pub struct Power {
    adc: BatteryAdc,
}

impl Power {
    pub(crate) fn new(adc1: ADC1<'static>, pin: Gpio10<'static>) -> Result<Self, EspError> {
        let config = AdcChannelConfig {
            attenuation: DB_12,
            calibration: Calibration::Curve,
            ..Default::default()
        };
        let adc = AdcChannelDriver::new(AdcDriver::new(adc1)?, pin, &config)?;
        Ok(Self { adc })
    }

    pub fn get_battery_voltage(&mut self) -> i16 {
        self.adc.read().map_or(0, power::battery_voltage_from_adc)
    }

    pub fn get_battery_level(&mut self) -> i32 {
        power::battery_level_from_voltage(self.get_battery_voltage() as f32)
    }
}
