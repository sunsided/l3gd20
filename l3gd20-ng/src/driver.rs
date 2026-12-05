//! The driver body, shared by the blocking and the async driver.
//!
//! [`define_driver!`] expands once with plain functions and once with `async` functions, and
//! inserts `.await` after every bus access. The bus-independent parts (command bytes, the
//! bring-up values, decoding and characteristics) are plain functions in this module.

use crate::{Characteristics, I16x3, Sample};
use l3gd20_registers::prelude::ToBits;
use l3gd20_registers::{
    Bandwidth, ControlRegister1, ControlRegister2, ControlRegister3, ControlRegister4,
    ControlRegister5, HighpassFilterMode, OutputDataRate, Register, SPI_AUTO_INCREMENT, SPI_READ,
    Sensitivity, StatusRegister, TemperatureRegister,
};

/// Mask for the six address bits `AD5..AD0` of the SPI command byte.
const REG_ADDR_MASK: u8 = 0b0011_1111;

/// Number of registers from `OUT_X_L` to `OUT_Z_H`.
pub(crate) const XYZ_LEN: usize = 6;

/// Number of registers from `OUT_TEMP` to `OUT_Z_H`.
pub(crate) const DATA_LEN: usize = 8;

/// Returns the register address of `R`.
pub(crate) fn address<R: Register>() -> u8 {
    R::REGISTER_ADDRESS.into_inner()
}

/// Returns the SPI command byte that reads one register at `address`.
pub(crate) const fn read_command(address: u8) -> u8 {
    SPI_READ | (address & REG_ADDR_MASK)
}

/// Returns the SPI command byte that reads consecutive registers from `address` on, with
/// address auto-increment.
pub(crate) const fn read_multi_command(address: u8) -> u8 {
    SPI_READ | SPI_AUTO_INCREMENT | (address & REG_ADDR_MASK)
}

/// Returns the SPI command byte that writes one register at `address`.
pub(crate) const fn write_command(address: u8) -> u8 {
    address & REG_ADDR_MASK
}

/// Returns the register writes of the bring-up, as `(address, value)` in bus order.
///
/// The sequence powers up all axes at 95 Hz with the narrowest bandwidth, turns off the
/// filter and the interrupts, selects ±250 °/s, and toggles `BOOT` to reload the trim.
pub(crate) fn reset_sequence() -> [(u8, u8); 6] {
    let ctrl1 = ControlRegister1::default()
        .with_power_up(true)
        .with_x_enable(true)
        .with_y_enable(true)
        .with_z_enable(true)
        .with_output_data_rate(OutputDataRate::Hz95)
        .with_bandwidth(Bandwidth::Narrowest);
    let ctrl2 = ControlRegister2::default()
        .with_hpm(HighpassFilterMode::NormalModeResetFilter)
        .with_hpcf(0);
    let ctrl3 = ControlRegister3::default()
        .with_i1int1(false)
        .with_i1boot(false)
        .with_int1_low(false)
        .with_i2drdy(false)
        .with_i2wtm(false)
        .with_i2orun(false)
        .with_i2empty(false)
        .with_open_drain(false);
    let ctrl4 = ControlRegister4::default()
        .with_block_data_update(false)
        .with_big_endian(false)
        .with_full_scale(Sensitivity::D250)
        .with_spi_serial_3wire(false);
    let boot = ControlRegister5::default().with_boot(true);
    let ctrl5 = ControlRegister5::default()
        .with_boot(false)
        .with_fifo_enable(false)
        .with_hpen(false)
        .with_int1_sel(0)
        .with_out_sel(0);

    [
        (address::<ControlRegister1>(), ctrl1.to_bits()),
        (address::<ControlRegister2>(), ctrl2.to_bits()),
        (address::<ControlRegister3>(), ctrl3.to_bits()),
        (address::<ControlRegister4>(), ctrl4.to_bits()),
        (address::<ControlRegister5>(), boot.to_bits()),
        (address::<ControlRegister5>(), ctrl5.to_bits()),
    ]
}

/// Decodes the burst `OUT_X_L..=OUT_Z_H` into the three axes.
pub(crate) fn decode_xyz(buffer: [u8; XYZ_LEN]) -> I16x3 {
    // Little-endian with the reset value of `CTRL_REG4.BLE`, which the driver keeps.
    let [xl, xh, yl, yh, zl, zh] = buffer;
    I16x3::new(
        i16::from_le_bytes([xl, xh]),
        i16::from_le_bytes([yl, yh]),
        i16::from_le_bytes([zl, zh]),
    )
}

/// Decodes the burst `OUT_TEMP..=OUT_Z_H` into temperature, status and the three axes.
pub(crate) fn decode_data(buffer: [u8; DATA_LEN]) -> Sample {
    let [temp, status, xl, xh, yl, yh, zl, zh] = buffer;
    let xyz = decode_xyz([xl, xh, yl, yh, zl, zh]);
    let temperature = TemperatureRegister::from_bits(temp).temp();

    Sample::new(
        temperature,
        xyz.x,
        xyz.y,
        xyz.z,
        StatusRegister::from_bits(status),
    )
}

/// Computes the sensor characteristics from the raw temperature and the configuration.
pub(crate) fn characteristics(
    temperature: i8,
    reg1: ControlRegister1,
    reg4: ControlRegister4,
) -> Characteristics {
    let temperature = f32::from(temperature);
    let (full_scale, sensitivity, zero_rate_noise, temp_coefficient) = match reg4.full_scale() {
        Sensitivity::D250 => (250, 8.75 * 0.001, 10.0, 0.03),
        Sensitivity::D500 => (500, 17.5 * 0.001, 15.0, 0.03),
        Sensitivity::D2000 => (2000, 70.0 * 0.001, 75.0, 0.04),
        Sensitivity::D2000_11 => (2000, 70.0 * 0.001, 75.0, 0.05),
    };

    Characteristics {
        full_scale,
        sensitivity,
        zero_rate_noise,
        zero_rate_level_temp: temp_coefficient * temperature,
        rate_noise_density: 0.03 * reg1.bandwidth().sqrt_hz_at(reg1.output_data_rate()),
    }
}

/// Defines the driver struct `L3GD20SPI` and its methods.
///
/// `$spi` is the SPI device trait, `$doc` is the struct documentation, `$($async)?` is empty
/// or `async`, and `$($await)*` is empty or `.await`.
macro_rules! define_driver {
    (
        $spi:path,
        $doc:literal,
        [$($async:tt)?],
        [$($await:tt)*]
    ) => {
        use $crate::driver::{
            DATA_LEN, XYZ_LEN, address, characteristics, decode_data, decode_xyz,
            read_command, read_multi_command, reset_sequence, write_command,
        };
        use $crate::{Characteristics, Error, I16x3, Sample};
        use embedded_hal::spi::Operation;
        use l3gd20_registers::prelude::TryFromBits;
        use l3gd20_registers::{
            ControlRegister1, ControlRegister3, ControlRegister4, L3GD20_WHO_AM_I,
            OutputDataRate, ReadableRegister, Bandwidth, Sensitivity, OutXLow,
            TemperatureRegister, WhoAmI, WritableRegister,
        };

        #[doc = $doc]
        ///
        /// The [`SpiDevice`](embedded_hal::spi::SpiDevice) owns the chip select. To share a
        /// bus, use one of the `SpiDevice` implementations of
        /// [`embedded-hal-bus`](https://crates.io/crates/embedded-hal-bus).
        #[derive(Debug)]
        pub struct L3GD20SPI<SPI> {
            /// The SPI device, with its chip select.
            spi: SPI,
        }

        impl<SPI> L3GD20SPI<SPI> {
            /// Consumes the driver and returns the SPI device.
            pub fn release(self) -> SPI {
                self.spi
            }
        }

        impl<SPI: $spi> L3GD20SPI<SPI> {
            /// Creates the driver and applies the default configuration (see
            /// [`reset`](Self::reset)).
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn new(spi: SPI) -> Result<Self, Error<SPI::Error>> {
                let mut device = Self { spi };
                device.reset() $($await)* ?;
                Ok(device)
            }

            /// Identifies this chip by querying the `WHO_AM_I` register.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if the transfer fails.
            pub $($async)? fn identify(&mut self) -> Result<bool, Error<SPI::Error>> {
                let ident = self.read_register::<WhoAmI>() $($await)* ?.ident();
                if ident == L3GD20_WHO_AM_I {
                    return Ok(true);
                }

                #[cfg(feature = "defmt")]
                defmt::debug!("L3GD20 sensor identification failed; got {:08b}", ident);
                Ok(false)
            }

            /// Resets the device to reasonable defaults: all axes on at 95 Hz, the
            /// narrowest bandwidth, ±250 °/s, no filter and no interrupts.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn reset(&mut self) -> Result<(), Error<SPI::Error>> {
                for (register, value) in reset_sequence() {
                    self.write_raw(register, value) $($await)* ?;
                }

                Ok(())
            }

            /// Powers the device up and enables all axes.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn power_up(&mut self) -> Result<(), Error<SPI::Error>> {
                self.modify_register(|reg: ControlRegister1| {
                    reg.with_power_up(true)
                        .with_x_enable(true)
                        .with_y_enable(true)
                        .with_z_enable(true)
                })
                $($await)*
            }

            /// Sets the device to sleep mode: powered, with all axes off.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn sleep_mode(&mut self) -> Result<(), Error<SPI::Error>> {
                self.modify_register(|reg: ControlRegister1| {
                    reg.with_power_up(true)
                        .with_x_enable(false)
                        .with_y_enable(false)
                        .with_z_enable(false)
                })
                $($await)*
            }

            /// Powers the device down.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn power_down(&mut self) -> Result<(), Error<SPI::Error>> {
                self.modify_register(|reg: ControlRegister1| reg.with_power_up(false)) $($await)*
            }

            /// Enables or disables the data-ready interrupt on `DRDY/INT2`.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn enable_data_ready(&mut self, enabled: bool) -> Result<(), Error<SPI::Error>> {
                self.modify_register(|reg: ControlRegister3| reg.with_i2drdy(enabled)) $($await)*
            }

            /// Sets the output data rate.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn set_odr(&mut self, data_rate: OutputDataRate) -> Result<(), Error<SPI::Error>> {
                self.modify_register(|reg: ControlRegister1| reg.with_output_data_rate(data_rate))
                    $($await)*
            }

            /// Sets the full scale.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn set_sensitivity(&mut self, fs: Sensitivity) -> Result<(), Error<SPI::Error>> {
                self.modify_register(|reg: ControlRegister4| reg.with_full_scale(fs)) $($await)*
            }

            /// Sets the bandwidth.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn set_bandwidth(&mut self, bandwidth: Bandwidth) -> Result<(), Error<SPI::Error>> {
                self.modify_register(|reg: ControlRegister1| reg.with_bandwidth(bandwidth)) $($await)*
            }

            /// Obtains the sensor characteristics.
            ///
            /// The result depends on the current configuration and temperature. Read it
            /// again after a change of the configuration.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails.
            pub $($async)? fn characteristics(&mut self) -> Result<Characteristics, Error<SPI::Error>> {
                let temperature = self.temp_raw() $($await)* ?;
                let reg1 = self.read_register::<ControlRegister1>() $($await)* ?;
                let reg4 = self.read_register::<ControlRegister4>() $($await)* ?;
                Ok(characteristics(temperature, reg1, reg4))
            }

            /// Reads the raw temperature from the `OUT_TEMP` register.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if the transfer fails.
            pub $($async)? fn temp_raw(&mut self) -> Result<i8, Error<SPI::Error>> {
                Ok(self.read_register::<TemperatureRegister>() $($await)* ?.temp())
            }

            /// Reads the X, Y and Z axes in one transfer.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if the transfer fails.
            pub $($async)? fn xyz_raw(&mut self) -> Result<I16x3, Error<SPI::Error>> {
                let mut buffer = [0; XYZ_LEN];
                self.read_multi(address::<OutXLow>(), &mut buffer) $($await)* ?;
                Ok(decode_xyz(buffer))
            }

            /// Reads temperature, status and the three axes in one transfer.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if the transfer fails.
            pub $($async)? fn data_raw(&mut self) -> Result<Sample, Error<SPI::Error>> {
                let mut buffer = [0; DATA_LEN];
                self.read_multi(address::<TemperatureRegister>(), &mut buffer) $($await)* ?;
                Ok(decode_data(buffer))
            }

            /// Reads one register.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if the transfer fails, or the decode error of `R`, for
            /// example [`Error::InvalidFifoMode`].
            pub $($async)? fn read_register<R>(&mut self) -> Result<R, Error<SPI::Error>>
            where
                R: ReadableRegister,
                Error<SPI::Error>: From<<R as TryFromBits<u8>>::Error>,
            {
                let mut buffer = [0];
                let command = read_command(address::<R>());
                self.spi
                    .transaction(&mut [Operation::Write(&[command]), Operation::Read(&mut buffer)])
                    $($await)*
                    .map_err(Error::Spi)?;
                let [value] = buffer;
                Ok(R::try_from_bits(value)?)
            }

            /// Writes one register.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if the transfer fails.
            pub $($async)? fn write_register<B, R>(&mut self, register: B) -> Result<(), Error<SPI::Error>>
            where
                B: core::borrow::Borrow<R>,
                R: WritableRegister,
            {
                self.write_raw(address::<R>(), register.borrow().to_bits()) $($await)*
            }

            /// Reads one register, applies `f`, and writes the result back.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Spi`] if a transfer fails, or the decode error of `R`.
            pub $($async)? fn modify_register<F, R>(&mut self, f: F) -> Result<(), Error<SPI::Error>>
            where
                F: FnOnce(R) -> R,
                R: ReadableRegister + WritableRegister,
                Error<SPI::Error>: From<<R as TryFromBits<u8>>::Error>,
            {
                let register: R = self.read_register() $($await)* ?;
                self.write_register(f(register)) $($await)*
            }

            /// Writes `value` to the register at `register`.
            $($async)? fn write_raw(&mut self, register: u8, value: u8) -> Result<(), Error<SPI::Error>> {
                self.spi.write(&[write_command(register), value]) $($await)* .map_err(Error::Spi)
            }

            /// Reads consecutive registers from `start` on, with address auto-increment.
            $($async)? fn read_multi(&mut self, start: u8, buffer: &mut [u8]) -> Result<(), Error<SPI::Error>> {
                let command = read_multi_command(start);
                self.spi
                    .transaction(&mut [Operation::Write(&[command]), Operation::Read(buffer)])
                    $($await)*
                    .map_err(Error::Spi)
            }
        }
    };
}

pub(crate) use define_driver;
