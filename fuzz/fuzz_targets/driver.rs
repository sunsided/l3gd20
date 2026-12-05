//! Fuzzes the driver against a device in an arbitrary state.
//!
//! The input sets the angular rate, the temperature, the configuration after the bring-up, and
//! the raw bytes of every register the driver reads: a clone, a faulty device or a corrupted
//! bus can return anything. The driver must never panic, must decode every burst into the
//! little-endian words, and must report a reserved FIFO mode as an error.

#![no_main]

use core::cell::RefCell;
use l3gd20_ng::{Error, L3GD20SPI};
use l3gd20_registers::{FifoControlRegister, RegisterAddress as Reg};
use l3gd20_sim::{FakeSpi, L3gd20Model};
use libfuzzer_sys::fuzz_target;

/// The registers the driver reads, in address order from `OUT_TEMP`.
const DATA: [Reg; 8] = [
    Reg::OUT_TEMP,
    Reg::STATUS_REG,
    Reg::OUT_X_L,
    Reg::OUT_X_H,
    Reg::OUT_Y_L,
    Reg::OUT_Y_H,
    Reg::OUT_Z_L,
    Reg::OUT_Z_H,
];

/// The decoded input of one run.
#[derive(Debug, arbitrary::Arbitrary)]
struct Input {
    /// The angular rate the sensor sees, in LSB.
    rate: [i16; 3],
    /// The die temperature, in LSB.
    temperature: i8,
    /// `CTRL_REG1` and `CTRL_REG4` after the bring-up.
    ctrl: [u8; 2],
    /// Microseconds of sampling before the reads.
    elapsed_us: u16,
    /// Raw bytes that replace `WHO_AM_I`, `FIFO_CTRL_REG` and the data registers, if set.
    raw: Option<([u8; 2], [u8; 8])>,
}

/// Checks the bursts against the register file of the model.
fn check_bursts(gyro: &mut L3GD20SPI<FakeSpi<'_>>, model: &RefCell<L3gd20Model>) {
    let regs = DATA.map(|reg| model.borrow().register(reg));
    let axis = |at: usize| i16::from_le_bytes([regs[at], regs[at + 1]]);

    let xyz = gyro.xyz_raw().unwrap();
    assert_eq!((xyz.x, xyz.y, xyz.z), (axis(2), axis(4), axis(6)));

    let data = gyro.data_raw().unwrap();
    assert_eq!(data.temperature, i8::from_le_bytes([regs[0]]));
    assert_eq!((*data.x, *data.y, *data.z), (axis(2), axis(4), axis(6)));
}

fuzz_target!(|input: Input| {
    let model = RefCell::new(L3gd20Model::new());
    let [x, y, z] = input.rate;
    model.borrow_mut().set_rate(x, y, z);
    model.borrow_mut().set_temperature(input.temperature);
    let mut gyro = L3GD20SPI::new(FakeSpi::new(&model)).unwrap();

    {
        let mut chip = model.borrow_mut();
        chip.set_register(Reg::CTRL_REG1, input.ctrl[0]);
        chip.set_register(Reg::CTRL_REG4, input.ctrl[1]);
        chip.tick(u32::from(input.elapsed_us));
        if let Some(([who_am_i, fifo], data)) = input.raw {
            chip.set_register(Reg::WHO_AM_I, who_am_i);
            chip.set_register(Reg::FIFO_CTRL_REG, fifo);
            for (reg, value) in DATA.into_iter().zip(data) {
                chip.set_register(reg, value);
            }
        }
    }

    gyro.identify().unwrap();
    check_bursts(&mut gyro, &model);
    gyro.characteristics().unwrap();
    match gyro.read_register::<FifoControlRegister>() {
        Ok(fifo) => assert!(fifo.fifo_mode().is_ok()),
        Err(Error::InvalidFifoMode(error)) => assert!(error.mode() >= 5),
        Err(error) => panic!("unexpected error {error:?}"),
    }
});
