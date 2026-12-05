//! [`fake_bus`] adapters for the [`L3gd20Model`].

use crate::L3gd20Model;
use core::cell::RefCell;
use fake_bus::{Clock, I2cTarget, SpiTarget};

/// An I²C bus with a single [`L3gd20Model`] attached.
///
/// The model is shared through a [`RefCell`] so that tests can change the angular rate while
/// a driver owns the bus. For a bus shared with other models, use [`fake_bus::FakeI2c`] with
/// an array of targets.
pub type FakeI2c<'a> = fake_bus::FakeI2c<&'a RefCell<L3gd20Model>>;

/// An SPI device (bus plus chip select) with an [`L3gd20Model`] attached.
///
/// Every transaction is one chip-select cycle. The model does not distinguish between
/// 3-wire and 4-wire mode.
pub type FakeSpi<'a> = fake_bus::FakeSpi<'a, L3gd20Model>;

/// A delay provider that advances the time of an [`L3gd20Model`] instead of waiting.
pub type FakeDelay<'a> = fake_bus::FakeDelay<'a, L3gd20Model>;

impl I2cTarget for L3gd20Model {
    fn address(&self) -> u8 {
        L3gd20Model::address(self)
    }

    fn start(&mut self, is_read: bool) -> bool {
        self.i2c_start(is_read)
    }

    fn write(&mut self, byte: u8) -> bool {
        self.i2c_write(byte)
    }

    fn read(&mut self) -> u8 {
        self.i2c_read()
    }
}

impl SpiTarget for L3gd20Model {
    fn select(&mut self) {
        self.spi_select();
    }

    fn transfer(&mut self, mosi: u8) -> u8 {
        self.spi_transfer(mosi)
    }
}

impl Clock for L3gd20Model {
    fn advance_ns(&mut self, ns: u64) {
        for us in self.ticks.advance_u32(ns) {
            self.tick(us);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fake_bus::embedded_hal::delay::DelayNs;
    use fake_bus::embedded_hal::i2c::{ErrorKind, I2c, NoAcknowledgeSource};
    use fake_bus::embedded_hal::spi::{Operation, SpiDevice};

    #[test]
    fn i2c_write_read() {
        let model = RefCell::new(L3gd20Model::new());
        let mut bus = FakeI2c::new(&model);
        let mut id = [0];
        bus.write_read(0x6A, &[0x0F], &mut id).unwrap();
        assert_eq!(id, [0xD4]);
    }

    #[test]
    fn i2c_wrong_address_nacks() {
        let model = RefCell::new(L3gd20Model::new());
        let mut bus = FakeI2c::new(&model);
        assert_eq!(
            bus.write(0x6B, &[0x0F]),
            Err(ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address))
        );
    }

    #[test]
    fn i2c_sdo_high_selects_other_address() {
        let model = RefCell::new(L3gd20Model::new());
        model.borrow_mut().set_sdo(true);
        let mut bus = FakeI2c::new(&model);
        let mut id = [0];
        bus.write_read(0x6B, &[0x0F], &mut id).unwrap();
        assert_eq!(id, [0xD4]);
    }

    #[test]
    fn i2c_burst_needs_auto_increment_bit() {
        let model = RefCell::new(L3gd20Model::new());
        let mut bus = FakeI2c::new(&model);
        bus.write(0x6A, &[0x80 | 0x20, 0x0F, 0x01]).unwrap();
        let mut ctrl = [0; 2];
        bus.write_read(0x6A, &[0x80 | 0x20], &mut ctrl).unwrap();
        assert_eq!(ctrl, [0x0F, 0x01]);
        bus.write_read(0x6A, &[0x20], &mut ctrl).unwrap();
        assert_eq!(ctrl, [0x0F, 0x0F]);
    }

    #[test]
    fn i2c_async_write_read() {
        let model = RefCell::new(L3gd20Model::new());
        let mut bus = FakeI2c::new(&model);
        let mut id = [0];
        embassy_futures::block_on(fake_bus::embedded_hal_async::i2c::I2c::write_read(
            &mut bus,
            0x6A,
            &[0x0F],
            &mut id,
        ))
        .unwrap();
        assert_eq!(id, [0xD4]);
    }

    #[test]
    fn spi_read_who_am_i() {
        let model = RefCell::new(L3gd20Model::new());
        let mut spi = FakeSpi::new(&model);
        let mut buf = [0x80 | 0x0F, 0];
        spi.transfer_in_place(&mut buf).unwrap();
        assert_eq!(buf[1], 0xD4);
    }

    #[test]
    fn spi_write_then_read_burst() {
        let model = RefCell::new(L3gd20Model::new());
        let mut spi = FakeSpi::new(&model);
        spi.write(&[0x40 | 0x32, 1, 2, 3, 4, 5, 6]).unwrap();

        let mut buf = [0; 6];
        spi.transaction(&mut [Operation::Write(&[0xC0 | 0x32]), Operation::Read(&mut buf)])
            .unwrap();
        assert_eq!(buf, [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn delay_advances_time() {
        let model = RefCell::new(L3gd20Model::new());
        // Powered up, all axes, 95 Hz.
        model.borrow_mut().spi_select();
        model.borrow_mut().spi_transfer(0x20);
        model.borrow_mut().spi_transfer(0x0F);
        let mut delay = FakeDelay::new(&model);

        delay.delay_us(10_000);
        assert_eq!(
            model
                .borrow()
                .register(l3gd20_registers::RegisterAddress::STATUS_REG),
            0
        );
        delay.delay_us(600);
        assert_eq!(
            model
                .borrow()
                .register(l3gd20_registers::RegisterAddress::STATUS_REG),
            0x0F
        );
    }
}
