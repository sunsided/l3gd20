//! Property tests of the decode paths: the burst reads against the angular rate of the model,
//! the read-modify-write against the register bits, and the FIFO mode decode for every byte.

use core::cell::RefCell;
use l3gd20_ng::{Error, L3GD20SPI};
use l3gd20_registers::{FifoControlRegister, RegisterAddress, Sensitivity};
use l3gd20_sim::{FakeSpi, L3gd20Model};
use proptest::prelude::*;

/// Returns any full scale.
fn sensitivity() -> impl Strategy<Value = Sensitivity> {
    prop_oneof![
        Just(Sensitivity::D250),
        Just(Sensitivity::D500),
        Just(Sensitivity::D2000),
        Just(Sensitivity::D2000_11),
    ]
}

proptest! {
    /// Checks that the bursts decode every angular rate and temperature.
    #[test]
    fn bursts_decode_rate_and_temperature(rate in any::<[i16; 3]>(), temperature in any::<i8>()) {
        let model = RefCell::new(L3gd20Model::new());
        let mut gyro = L3GD20SPI::new(FakeSpi::new(&model)).unwrap();
        model.borrow_mut().set_rate(rate[0], rate[1], rate[2]);
        model.borrow_mut().set_temperature(temperature);
        let period = model.borrow().sample_period_us();
        model.borrow_mut().tick(period);

        let xyz = gyro.xyz_raw().unwrap();
        prop_assert_eq!([xyz.x, xyz.y, xyz.z], rate);

        let sample = gyro.data_raw().unwrap();
        prop_assert_eq!(sample.temperature, temperature);
        prop_assert_eq!([*sample.x, *sample.y, *sample.z], rate);
    }

    /// Checks that `set_sensitivity` changes the `FS` bits of `CTRL_REG4` only.
    #[test]
    fn set_sensitivity_keeps_other_bits(before in any::<u8>(), fs in sensitivity()) {
        let model = RefCell::new(L3gd20Model::new());
        let mut gyro = L3GD20SPI::new(FakeSpi::new(&model)).unwrap();
        model.borrow_mut().set_register(RegisterAddress::CTRL_REG4, before);

        gyro.set_sensitivity(fs).unwrap();

        let after = model.borrow().register(RegisterAddress::CTRL_REG4);
        prop_assert_eq!(after & !0b0011_0000, before & !0b0011_0000);
        prop_assert_eq!((after >> 4_u8) & 0b11, fs.into_bits());
    }

    /// Checks that `FIFO_CTRL_REG` decodes or fails for every byte, and never panics.
    #[test]
    fn fifo_mode_decodes_or_fails(value in any::<u8>()) {
        let model = RefCell::new(L3gd20Model::new());
        let mut gyro = L3GD20SPI::new(FakeSpi::new(&model)).unwrap();
        model.borrow_mut().set_register(RegisterAddress::FIFO_CTRL_REG, value);

        let mode = value >> 5_u8;
        match gyro.read_register::<FifoControlRegister>() {
            Ok(register) => prop_assert!(register.fifo_mode().is_ok()),
            Err(Error::InvalidFifoMode(error)) => prop_assert_eq!(error.mode(), mode),
            Err(error) => prop_assert!(false, "unexpected error {error:?}"),
        }
    }
}
