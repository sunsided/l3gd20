//! # STMicroelectronics L3GD20 behavioral model
//!
//! A register-level model of the L3GD20 gyroscope, used as a fake I²C bus ([`FakeI2c`]) or
//! SPI device ([`FakeSpi`]) in host tests of the `l3gd20-ng` driver, with a delay
//! ([`FakeDelay`]) that advances the model's time.
//!
//! The model implements:
//!
//! - the I²C protocol (register address write, auto-increment with the MSB of the address)
//!   and the SPI protocol (read bit, auto-increment bit and address, then data),
//! - power-down, sleep and normal mode, the axis enables and the output data rate,
//! - the data-available and overrun flags of `STATUS_REG`, cleared by reading the high byte
//!   of an axis,
//! - swapped byte order (`BLE`),
//! - `BOOT`, which clears itself,
//! - read-only registers that ignore writes.
//!
//! ## Not modelled
//!
//! The high-pass filter, the FIFO, the interrupt generator, the INT1/DRDY pins and block data
//! update (`BDU`). Their bits can be written and read back, but do not change the output.
//! `FIFO_SRC_REG` and `INT1_SRC` read `0`.
//!
//! ## Assumptions
//!
//! The angular rate is set in LSB, so the output does not depend on the full scale.
//! `OUT_TEMP` updates with every sample, not at 1 Hz. `ZYXDA` and `ZYXOR` are set while any
//! axis has new data or an overrun. Sample periods are whole microseconds, rounded down.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod bus;

pub use bus::{FakeDelay, FakeI2c, FakeSpi};

use l3gd20_registers::{
    ControlRegister1, ControlRegister4, ControlRegister5, DEFAULT_DEVICE_ADDRESS,
    I2C_AUTO_INCREMENT, L3GD20_WHO_AM_I, OutputDataRate, RegisterAddress as Reg,
    SPI_AUTO_INCREMENT, SPI_READ,
};

/// Mask for the six address bits of the register file.
const ADDRESS_MASK: u8 = 0x3F;

/// Register addresses that accept writes.
const WRITABLE: &[Reg] = &[
    Reg::CTRL_REG1,
    Reg::CTRL_REG2,
    Reg::CTRL_REG3,
    Reg::CTRL_REG4,
    Reg::CTRL_REG5,
    Reg::REFERENCE,
    Reg::FIFO_CTRL_REG,
    Reg::INT1_CFG,
    Reg::INT1_TSH_XH,
    Reg::INT1_TSH_XL,
    Reg::INT1_TSH_YH,
    Reg::INT1_TSH_YL,
    Reg::INT1_TSH_ZH,
    Reg::INT1_TSH_ZL,
    Reg::INT1_DURATION,
];

/// Per axis (X, Y, Z): the low output register, the data-available bit and the overrun bit
/// of `STATUS_REG`.
const AXES: [(Reg, u8, u8); 3] = [
    (Reg::OUT_X_L, 0x01, 0x10),
    (Reg::OUT_Y_L, 0x02, 0x20),
    (Reg::OUT_Z_L, 0x04, 0x40),
];

/// `ZYXDA` in `STATUS_REG`.
const ZYXDA: u8 = 0x08;

/// `ZYXOR` in `STATUS_REG`.
const ZYXOR: u8 = 0x80;

/// The phase of an SPI transfer.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum SpiState {
    /// The next byte holds the read bit, the auto-increment bit and the register address.
    Command,
    /// The transfer reads registers.
    Read,
    /// The transfer writes registers.
    Write,
}

/// A behavioral model of the L3GD20.
#[derive(Debug, Clone)]
pub struct L3gd20Model {
    /// The register file, indexed by the 6-bit register address.
    regs: [u8; 64],
    /// The register address of the next data byte.
    pointer: u8,
    /// `true` if the pointer advances after each data byte.
    increment: bool,
    /// `true` until the first byte of an I²C write transaction set the register pointer.
    expect_pointer: bool,
    /// The level of the SDO pin, which selects the low bit of the I²C address.
    sdo: bool,
    /// The angular rate seen by the sensor, in LSB.
    rate: [i16; 3],
    /// The die temperature, in °C relative to an unspecified offset (two's complement).
    temperature: i8,
    /// Time since the last sample.
    elapsed_us: u32,
    /// Converts the nanoseconds of [`fake_bus::Clock`] to the whole microseconds of
    /// [`Self::tick`].
    ticks: fake_bus::Micros,
    /// The phase of the current SPI transfer.
    spi: SpiState,
}

impl Default for L3gd20Model {
    fn default() -> Self {
        Self::new()
    }
}

impl L3gd20Model {
    /// Creates a model freshly out of power-on reset, in power-down mode, with SDO low.
    #[must_use]
    pub fn new() -> Self {
        let mut model = Self {
            regs: [0; 64],
            pointer: 0,
            increment: false,
            expect_pointer: false,
            sdo: false,
            rate: [0; 3],
            temperature: 0,
            elapsed_us: 0,
            ticks: fake_bus::Micros::new(),
            spi: SpiState::Command,
        };

        model.power_on();
        model
    }

    /// Resets the model as by a power cycle. Keeps the SDO level, the rate and the
    /// temperature.
    pub fn power_on(&mut self) {
        self.regs = [0; 64];
        self.set_register(Reg::WHO_AM_I, L3GD20_WHO_AM_I);
        self.set_register(Reg::CTRL_REG1, ControlRegister1::new().into());
        self.pointer = 0;
        self.increment = false;
        self.expect_pointer = false;
        self.elapsed_us = 0;
        self.spi = SpiState::Command;
    }

    /// The 7-bit I²C address of the model, selected by the SDO pin.
    #[must_use]
    pub fn address(&self) -> u8 {
        DEFAULT_DEVICE_ADDRESS | u8::from(self.sdo)
    }

    /// Sets the level of the SDO pin, which selects the low bit of the I²C address.
    pub fn set_sdo(&mut self, high: bool) {
        self.sdo = high;
    }

    /// Reads a register directly, bypassing the bus and its side effects.
    #[must_use]
    pub fn register(&self, reg: Reg) -> u8 {
        self.byte(reg.addr())
    }

    /// Writes a register directly, bypassing the bus and its side effects.
    ///
    /// This also writes read-only registers, to model a faulty chip or a corrupted bus.
    pub fn set_register(&mut self, reg: Reg, value: u8) {
        *self.byte_mut(reg.addr()) = value;
    }

    /// Sets the angular rate seen by the sensor, in LSB.
    ///
    /// The rate shows in the output registers with the next sample.
    pub fn set_rate(&mut self, x: i16, y: i16, z: i16) {
        self.rate = [x, y, z];
    }

    /// Sets the die temperature, in LSB (1 LSB per °C, two's complement).
    pub fn set_temperature(&mut self, raw: i8) {
        self.temperature = raw;
    }

    /// The sample period at the configured output data rate, in whole microseconds.
    #[must_use]
    pub fn sample_period_us(&self) -> u32 {
        let hz = match self.ctrl1().output_data_rate() {
            OutputDataRate::Hz95 => 95,
            OutputDataRate::Hz190 => 190,
            OutputDataRate::Hz380 => 380,
            OutputDataRate::Hz760 => 760,
        };

        1_000_000_u32.checked_div(hz).unwrap_or(u32::MAX)
    }

    /// Advances time by `us` microseconds. In normal mode, the model samples at the
    /// configured output data rate.
    pub fn tick(&mut self, us: u32) {
        let ctrl1 = self.ctrl1();
        let sampling =
            ctrl1.power_up() && (ctrl1.x_enable() || ctrl1.y_enable() || ctrl1.z_enable());
        if !sampling {
            return;
        }

        let period_us = self.sample_period_us();
        self.elapsed_us = self.elapsed_us.saturating_add(us);
        while self.elapsed_us >= period_us {
            self.elapsed_us = self.elapsed_us.saturating_sub(period_us);
            self.sample();
        }
    }

    /// Returns the register at `addr` from the register file.
    #[expect(
        clippy::indexing_slicing,
        reason = "the address is masked to 6 bits and the register file has 64 bytes"
    )]
    fn byte(&self, addr: u8) -> u8 {
        self.regs[usize::from(addr & ADDRESS_MASK)]
    }

    /// Returns the register at `addr` in the register file for writing.
    #[expect(
        clippy::indexing_slicing,
        reason = "the address is masked to 6 bits and the register file has 64 bytes"
    )]
    fn byte_mut(&mut self, addr: u8) -> &mut u8 {
        &mut self.regs[usize::from(addr & ADDRESS_MASK)]
    }

    /// Returns `CTRL_REG1`.
    fn ctrl1(&self) -> ControlRegister1 {
        ControlRegister1::from(self.register(Reg::CTRL_REG1))
    }

    /// Takes one measurement of the enabled axes and the temperature.
    fn sample(&mut self) {
        let ctrl1 = self.ctrl1();
        let swap = ControlRegister4::from(self.register(Reg::CTRL_REG4)).big_endian();
        let enabled = [ctrl1.x_enable(), ctrl1.y_enable(), ctrl1.z_enable()];
        let mut status = self.register(Reg::STATUS_REG);

        for ((&(low, available, overrun), rate), on) in AXES.iter().zip(self.rate).zip(enabled) {
            if !on {
                continue;
            }

            let [first, second] = if swap {
                rate.to_be_bytes()
            } else {
                rate.to_le_bytes()
            };
            *self.byte_mut(low.addr()) = first;
            *self.byte_mut(low.addr().wrapping_add(1)) = second;
            if status & available != 0 {
                status |= overrun;
            }
            status |= available;
        }

        self.set_register(Reg::OUT_TEMP, self.temperature.to_le_bytes()[0]);
        self.set_status(status);
    }

    /// Writes `STATUS_REG` with `ZYXDA` and `ZYXOR` derived from the per-axis bits.
    fn set_status(&mut self, status: u8) {
        let per_axis = status & 0x77;
        let any_available = if per_axis & 0x07 != 0 { ZYXDA } else { 0 };
        let any_overrun = if per_axis & 0x70 != 0 { ZYXOR } else { 0 };
        self.set_register(Reg::STATUS_REG, per_axis | any_available | any_overrun);
    }

    /// Writes a data byte at the register pointer and advances the pointer.
    /// Writes to read-only registers are ignored.
    fn write_data(&mut self, byte: u8) {
        let addr = self.pointer;
        self.advance();
        let Some(&reg) = WRITABLE.iter().find(|r| r.addr() == addr) else {
            return;
        };

        match reg {
            // `BOOT` reloads the trim values and clears itself.
            Reg::CTRL_REG5 => {
                let value = ControlRegister5::from(byte).with_boot(false);
                self.set_register(reg, value.into());
            }
            _ => self.set_register(reg, byte),
        }
    }

    /// Reads the byte at the register pointer and advances the pointer.
    ///
    /// Reading the high byte of an axis clears its data-available and overrun flags.
    fn read_data(&mut self) -> u8 {
        let addr = self.pointer;
        let value = self.byte(addr);
        self.advance();

        for (low, available, overrun) in AXES {
            if addr == low.addr().wrapping_add(1) {
                let status = self.register(Reg::STATUS_REG) & !(available | overrun);
                self.set_status(status);
            }
        }

        value
    }

    /// Advances the register pointer if auto-increment is on.
    fn advance(&mut self) {
        if self.increment {
            self.pointer = self.pointer.wrapping_add(1) & ADDRESS_MASK;
        }
    }

    /// Starts an I²C transaction addressed to the model. Returns `true` to acknowledge.
    ///
    /// `is_read` selects a read (`true`) or write (`false`) transfer.
    pub fn i2c_start(&mut self, is_read: bool) -> bool {
        self.expect_pointer = !is_read;
        true
    }

    /// Writes a byte within an I²C write transfer. Returns `true` to acknowledge.
    ///
    /// The first byte sets the register pointer and, with its MSB, auto-increment.
    /// Subsequent bytes are written to the register pointer. Writes to read-only registers
    /// are ignored.
    pub fn i2c_write(&mut self, byte: u8) -> bool {
        if self.expect_pointer {
            self.pointer = byte & ADDRESS_MASK;
            self.increment = byte & I2C_AUTO_INCREMENT != 0;
            self.expect_pointer = false;
        } else {
            self.write_data(byte);
        }

        true
    }

    /// Reads the byte at the register pointer within an I²C read transfer.
    pub fn i2c_read(&mut self) -> u8 {
        self.read_data()
    }

    /// Starts an SPI transfer (chip select goes low).
    pub fn spi_select(&mut self) {
        self.spi = SpiState::Command;
    }

    /// Exchanges one byte within an SPI transfer and returns the byte shifted out.
    ///
    /// The first byte after [`Self::spi_select`] holds the read bit, the auto-increment bit
    /// and the register address. The following bytes read or write the register pointer.
    pub fn spi_transfer(&mut self, mosi: u8) -> u8 {
        match self.spi {
            SpiState::Command => {
                self.pointer = mosi & ADDRESS_MASK;
                self.increment = mosi & SPI_AUTO_INCREMENT != 0;
                self.spi = if mosi & SPI_READ != 0 {
                    SpiState::Read
                } else {
                    SpiState::Write
                };

                0
            }
            SpiState::Read => self.read_data(),
            SpiState::Write => {
                self.write_data(mosi);
                0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(model: &mut L3gd20Model, bytes: &[u8]) {
        model.spi_select();
        for &byte in bytes {
            model.spi_transfer(byte);
        }
    }

    fn read<const N: usize>(model: &mut L3gd20Model, command: u8) -> [u8; N] {
        model.spi_select();
        model.spi_transfer(SPI_READ | command);
        core::array::from_fn(|_| model.spi_transfer(0))
    }

    /// Powers up all axes at 95 Hz.
    fn power_up(model: &mut L3gd20Model) {
        write(model, &[0x20, 0x0F]);
    }

    #[test]
    fn power_on_state() {
        let mut model = L3gd20Model::new();
        assert_eq!(read::<1>(&mut model, 0x0F), [0xD4]);
        assert_eq!(read::<1>(&mut model, 0x20), [0x07]);
        assert_eq!(model.address(), 0x6A);
    }

    #[test]
    fn power_down_does_not_sample() {
        let mut model = L3gd20Model::new();
        model.set_rate(1, 2, 3);
        model.tick(1_000_000);
        assert_eq!(read::<1>(&mut model, 0x27), [0]);
    }

    #[test]
    fn samples_at_odr() {
        let mut model = L3gd20Model::new();
        model.set_rate(0x1234, -1, i16::MIN);
        model.set_temperature(-5);
        power_up(&mut model);
        model.tick(10_525);
        assert_eq!(read::<1>(&mut model, 0x27), [0]);
        model.tick(1);
        assert_eq!(
            read::<8>(&mut model, SPI_AUTO_INCREMENT | 0x26),
            [0xFB, 0x0F, 0x34, 0x12, 0xFF, 0xFF, 0x00, 0x80]
        );
        assert_eq!(read::<1>(&mut model, 0x27), [0]);
    }

    #[test]
    fn overrun_and_clear_per_axis() {
        let mut model = L3gd20Model::new();
        power_up(&mut model);
        model.tick(2 * model.sample_period_us());
        assert_eq!(read::<1>(&mut model, 0x27), [0xFF]);
        // Reading OUT_X_H clears X only.
        read::<1>(&mut model, 0x29);
        assert_eq!(read::<1>(&mut model, 0x27), [0b1110_1110]);
    }

    #[test]
    fn disabled_axis_keeps_its_output() {
        let mut model = L3gd20Model::new();
        model.set_rate(1, 2, 3);
        // Powered up, X only.
        write(&mut model, &[0x20, 0x0A]);
        model.tick(model.sample_period_us());
        assert_eq!(
            read::<6>(&mut model, SPI_AUTO_INCREMENT | 0x28),
            [1, 0, 0, 0, 0, 0]
        );
        assert_eq!(read::<1>(&mut model, 0x27), [0]);
    }

    #[test]
    fn sleep_mode_does_not_sample() {
        let mut model = L3gd20Model::new();
        write(&mut model, &[0x20, 0x08]);
        model.tick(1_000_000);
        assert_eq!(read::<1>(&mut model, 0x27), [0]);
    }

    #[test]
    fn ble_swaps_output_bytes() {
        let mut model = L3gd20Model::new();
        model.set_rate(0x0102, 0, 0);
        write(&mut model, &[0x23, 0x40]);
        power_up(&mut model);
        model.tick(model.sample_period_us());
        assert_eq!(
            read::<2>(&mut model, SPI_AUTO_INCREMENT | 0x28),
            [0x01, 0x02]
        );
    }

    #[test]
    fn boot_clears_itself() {
        let mut model = L3gd20Model::new();
        write(&mut model, &[0x24, 0xFF]);
        assert_eq!(read::<1>(&mut model, 0x24), [0x7F]);
    }

    #[test]
    fn read_only_registers_ignore_writes() {
        let mut model = L3gd20Model::new();
        write(&mut model, &[0x0F, 0x00]);
        write(&mut model, &[SPI_AUTO_INCREMENT | 0x26, 1, 2, 3]);
        assert_eq!(model.register(Reg::WHO_AM_I), L3GD20_WHO_AM_I);
        assert_eq!(read::<3>(&mut model, SPI_AUTO_INCREMENT | 0x26), [0, 0, 0]);
    }

    #[test]
    fn without_auto_increment_the_address_stays() {
        let mut model = L3gd20Model::new();
        assert_eq!(read::<2>(&mut model, 0x0F), [0xD4, 0xD4]);
    }

    #[test]
    fn auto_increment_wraps_at_six_bits() {
        let mut model = L3gd20Model::new();
        let bytes = read::<17>(&mut model, SPI_AUTO_INCREMENT | 0x3F);
        assert_eq!(bytes[16], L3GD20_WHO_AM_I, "the 17th byte comes from 0x0F");
    }
}
