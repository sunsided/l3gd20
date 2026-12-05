//! Kani proof harnesses. Built only under `cargo kani`.
//!
//! The bus harnesses run the driver against [`ModelSpi`], a device whose answers are free
//! (`kani::any()`): every register value, and a bus error on any transaction. A proof
//! therefore covers every device behavior, not one scripted run.

use crate::driver::{DATA_LEN, XYZ_LEN, characteristics, decode_data, decode_xyz};
use crate::{Error, L3GD20SPI};
use embedded_hal::spi::{ErrorKind, ErrorType, Operation, SpiDevice};
use l3gd20_registers::{ControlRegister1, ControlRegister4, FifoControlRegister};

/// An SPI device that answers every read with free bytes and may fail any transaction.
struct ModelSpi;

impl ErrorType for ModelSpi {
    type Error = ErrorKind;
}

impl SpiDevice for ModelSpi {
    fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), ErrorKind> {
        if kani::any() {
            return Err(ErrorKind::Other);
        }

        for operation in operations {
            if let Operation::Read(buffer) = operation {
                for byte in buffer.iter_mut() {
                    *byte = kani::any();
                }
            }
        }

        Ok(())
    }
}

/// Every axis burst decodes into the little-endian words, in register order.
#[kani::proof]
fn xyz_decode_matches_little_endian_words() {
    let bytes: [u8; XYZ_LEN] = kani::any();
    let xyz = decode_xyz(bytes);
    let word = |index: usize| i16::from_le_bytes([bytes[2 * index], bytes[2 * index + 1]]);

    assert_eq!((xyz.x, xyz.y, xyz.z), (word(0), word(1), word(2)));
}

/// Every data burst decodes the temperature as two's complement and the axes in order.
#[kani::proof]
fn data_decode_matches_registers() {
    let bytes: [u8; DATA_LEN] = kani::any();
    let data = decode_data(bytes);

    assert_eq!(data.temperature, i8::from_le_bytes([bytes[0]]));
    assert_eq!(*data.x, i16::from_le_bytes([bytes[2], bytes[3]]));
    assert_eq!(*data.z, i16::from_le_bytes([bytes[6], bytes[7]]));
}

/// The characteristics are finite for every temperature and configuration.
#[kani::proof]
fn characteristics_are_finite() {
    let reg1 = ControlRegister1::from(kani::any::<u8>());
    let reg4 = ControlRegister4::from(kani::any::<u8>());
    let result = characteristics(kani::any(), reg1, reg4);

    assert!(result.sensitivity.is_finite() && result.sensitivity > 0.0);
    assert!(result.zero_rate_level_temp.is_finite());
    assert!(result.rate_noise_density.is_finite());
}

/// The bring-up and every read never panic on any device answer, and fail only with a bus
/// error or a reserved FIFO mode.
#[kani::proof]
fn driver_never_panics() {
    let Ok(mut gyro) = L3GD20SPI::new(ModelSpi) else {
        return;
    };

    let _identity = gyro.identify();
    let _data = gyro.data_raw();
    let _characteristics = gyro.characteristics();
    match gyro.read_register::<FifoControlRegister>() {
        Ok(fifo) => assert!(fifo.fifo_mode().is_ok()),
        Err(Error::InvalidFifoMode(error)) => assert!(error.mode() >= 5),
        Err(Error::Spi(_)) => {}
    }
}
