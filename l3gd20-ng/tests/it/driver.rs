//! Driver tests against the behavioral model of `l3gd20-sim`.
//!
//! Every test in [`driver_tests!`] runs against the blocking driver and, with the `async`
//! feature, against the async driver. Test bodies call the driver through `aw!(…)`, which
//! awaits the call in the async variant.

use core::cell::RefCell;
use l3gd20_ng::Error;
use l3gd20_registers::*;
use l3gd20_sim::{FakeSpi, L3gd20Model};

/// Returns a model freshly out of power-on reset.
fn model() -> RefCell<L3gd20Model> {
    RefCell::new(L3gd20Model::new())
}

/// Returns a register of the model.
fn reg(model: &RefCell<L3gd20Model>, reg: RegisterAddress) -> u8 {
    model.borrow().register(reg)
}

/// Lets the model take one sample.
fn sample(model: &RefCell<L3gd20Model>) {
    let period = model.borrow().sample_period_us();
    model.borrow_mut().tick(period);
}

/// Defines each test once per driver API.
macro_rules! driver_tests {
    ($($(#[doc = $doc:literal])* $name:ident $body:block)*) => {
        /// The tests against the blocking driver.
        mod blocking {
            use super::*;
            use l3gd20_ng::L3GD20SPI as Driver;

            /// Calls the driver as is.
            macro_rules! aw {
                ($call:expr) => {
                    $call
                };
            }

            $(
                $(#[doc = $doc])*
                #[test]
                fn $name() $body
            )*
        }

        /// The tests against the async driver.
        #[cfg(feature = "async")]
        mod asynchronous {
            use super::*;
            use l3gd20_ng::asynch::L3GD20SPI as Driver;

            /// Awaits the driver call.
            macro_rules! aw {
                ($call:expr) => {
                    $call.await
                };
            }

            $(
                $(#[doc = $doc])*
                #[test]
                fn $name() {
                    embassy_futures::block_on(async $body)
                }
            )*
        }
    };
}

driver_tests! {
    /// Checks that `new` writes the bring-up configuration and ends with `BOOT` cleared.
    new_applies_default_configuration {
        let model = model();
        model.borrow_mut().set_register(RegisterAddress::CTRL_REG5, 0xFF);
        let _gyro = aw!(Driver::new(FakeSpi::new(&model))).unwrap();

        // Powered up, all axes, 95 Hz, narrowest bandwidth.
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG1), 0b0000_1111);
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG4), 0x00);
        // The boot toggle ends with boot cleared.
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG5), 0x00);
    }

    /// Checks that `identify` compares `WHO_AM_I` with the L3GD20 value.
    identify {
        let model = model();
        let mut gyro = aw!(Driver::new(FakeSpi::new(&model))).unwrap();
        assert!(aw!(gyro.identify()).unwrap());

        model.borrow_mut().set_register(RegisterAddress::WHO_AM_I, 0xD3);
        assert!(!aw!(gyro.identify()).unwrap());
    }

    /// Checks that a read-modify-write keeps the bits it does not change.
    modify_keeps_other_bits {
        let model = model();
        let mut gyro = aw!(Driver::new(FakeSpi::new(&model))).unwrap();
        aw!(gyro.set_odr(OutputDataRate::Hz760)).unwrap();
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG1), 0b1100_1111);
        aw!(gyro.sleep_mode()).unwrap();
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG1), 0b1100_1000);
    }

    /// Checks that the burst reads decode little-endian axes and the status.
    reads_little_endian_axes {
        let model = model();
        let mut gyro = aw!(Driver::new(FakeSpi::new(&model))).unwrap();
        model.borrow_mut().set_rate(0x1234, -1, i16::MIN);
        model.borrow_mut().set_temperature(0x19);
        sample(&model);

        let xyz = aw!(gyro.xyz_raw()).unwrap();
        assert_eq!((xyz.x, xyz.y, xyz.z), (0x1234, -1, i16::MIN));

        // The read cleared the data-available flags; the next sample sets them again.
        sample(&model);
        let data = aw!(gyro.data_raw()).unwrap();
        assert_eq!(data.temperature, 0x19);
        assert!(data.fresh());
        assert_eq!((*data.x, *data.y, *data.z), (0x1234, -1, i16::MIN));

        // Reading the high bytes cleared the data-available flags.
        assert!(aw!(gyro.data_raw()).unwrap().stale());
    }

    /// Checks that a reserved FIFO mode is an error, not a panic.
    reserved_fifo_mode_is_an_error {
        let model = model();
        let mut gyro = aw!(Driver::new(FakeSpi::new(&model))).unwrap();

        model.borrow_mut().set_register(RegisterAddress::FIFO_CTRL_REG, 0b0100_0011);
        let fifo = aw!(gyro.read_register::<FifoControlRegister>()).unwrap();
        assert_eq!(fifo.fifo_mode(), Ok(FifoMode::Stream));

        model.borrow_mut().set_register(RegisterAddress::FIFO_CTRL_REG, 0b1010_0000);
        let err = aw!(gyro.read_register::<FifoControlRegister>()).unwrap_err();
        assert!(matches!(err, Error::InvalidFifoMode(e) if e.mode() == 0b101));
        assert_eq!(err.to_string(), "reserved FIFO mode 0b101");
    }

    /// Checks that the temperature is a two's complement value.
    negative_temperature {
        let model = model();
        let mut gyro = aw!(Driver::new(FakeSpi::new(&model))).unwrap();
        model.borrow_mut().set_temperature(-5);
        sample(&model);
        assert_eq!(aw!(gyro.temp_raw()).unwrap(), -5);
        assert_eq!(aw!(gyro.data_raw()).unwrap().temperature, -5);
        assert!((aw!(gyro.characteristics()).unwrap().zero_rate_level_temp + 0.15).abs() < 1e-6);
    }

    /// Checks that the characteristics follow the configuration.
    characteristics_follow_configuration {
        let model = model();
        let mut gyro = aw!(Driver::new(FakeSpi::new(&model))).unwrap();
        aw!(gyro.set_odr(OutputDataRate::Hz380)).unwrap();
        aw!(gyro.set_bandwidth(Bandwidth::Narrow)).unwrap();
        aw!(gyro.set_sensitivity(Sensitivity::D500)).unwrap();

        let c = aw!(gyro.characteristics()).unwrap();
        assert_eq!(c.full_scale, 500);
        assert!((c.rate_noise_density - 0.03 * 5.0).abs() < 1e-6);
    }

    /// Checks the power and interrupt switches in `CTRL_REG1` and `CTRL_REG3`.
    power_and_interrupt_switches {
        let model = model();
        let mut gyro = aw!(Driver::new(FakeSpi::new(&model))).unwrap();

        aw!(gyro.power_down()).unwrap();
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG1), 0b0000_0111);
        aw!(gyro.power_up()).unwrap();
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG1), 0b0000_1111);
        aw!(gyro.enable_data_ready(true)).unwrap();
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG3), 0b0000_1000);
        aw!(gyro.enable_data_ready(false)).unwrap();
        assert_eq!(reg(&model, RegisterAddress::CTRL_REG3), 0);

        let _spi = gyro.release();
    }
}
