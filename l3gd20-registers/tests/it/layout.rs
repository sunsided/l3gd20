//! Checks register fields and addresses against the L3GD20 register map.

use l3gd20_registers::prelude::*;
use l3gd20_registers::*;

/// Checks the reset values of the register map.
#[test]
fn power_on_defaults() {
    assert_eq!(u8::from(WhoAmI::new()), 0xD4);
    assert_eq!(u8::from(ControlRegister1::new()), 0x07);
    assert_eq!(u8::from(ControlRegister4::new()), 0x00);
    assert_eq!(u8::from(FifoControlRegister::new()), 0x00);
}

/// Checks the field positions of `CTRL_REG1`.
#[test]
fn control_register_1_layout() {
    let reg = ControlRegister1::new()
        .with_output_data_rate(OutputDataRate::Hz760)
        .with_bandwidth(Bandwidth::Narrow)
        .with_power_up(true);
    assert_eq!(u8::from(reg), 0b1101_1111);
}

/// Checks the register and device addresses.
#[test]
fn addresses() {
    assert_eq!(
        <WhoAmI as hardware_registers::Register<RegisterAddress8, R1>>::REGISTER_ADDRESS,
        RegisterAddress8::new(0x0F)
    );
    assert_eq!(
        <OutZHigh as hardware_registers::Register<RegisterAddress8, R1>>::REGISTER_ADDRESS,
        RegisterAddress8::new(0x2D)
    );
    assert_eq!(
        <WhoAmI as I2CRegister<DeviceAddress7, RegisterAddress8, R1>>::DEFAULT_DEVICE_ADDRESS,
        DeviceAddress7::new(0x6A)
    );
}

/// Checks that `FIFO_CTRL_REG` rejects the reserved FIFO modes.
#[test]
fn fifo_control_rejects_reserved_modes() {
    let reg = FifoControlRegister::try_from_bits(0b0100_0101).unwrap();
    assert_eq!(reg.fifo_mode(), Ok(FifoMode::Stream));
    assert_eq!(reg.watermark(), 0b0_0101);
    assert_eq!(
        FifoControlRegister::try_from_bits(0b1010_0000).map_err(|e| e.mode()),
        Err(0b101)
    );
    assert_eq!(
        FifoControlRegister::try_from_bits(0b1111_1111).map_err(|e| e.mode()),
        Err(0b111)
    );
}

/// Checks that `Debug` prints a reserved FIFO mode instead of a panic.
#[test]
fn fifo_control_debug_does_not_panic() {
    assert_eq!(
        format!("{:?}", FifoControlRegister::from(0b1010_0011)),
        "FifoControlRegister { fifo_mode: Err(InvalidFifoMode(5)), watermark: 3 }"
    );
    assert_eq!(
        format!("{:?}", FifoControlRegister::from(0b0100_0001)),
        "FifoControlRegister { fifo_mode: Ok(Stream), watermark: 1 }"
    );
}

/// Checks that `OUT_TEMP` is a two's complement value.
#[test]
fn temperature_is_signed() {
    for (raw, celsius) in [(0xFB, -5), (0x19, 25), (0x80, -128), (0x7F, 127), (0x00, 0)] {
        let reg = TemperatureRegister::from(raw);
        assert_eq!(reg.temp(), celsius);
        assert_eq!(u8::from(reg), raw);
    }
}

/// Bit positions follow the register tables of the L3GD20 datasheet (`DocID022116`).
#[test]
fn flag_layouts() {
    let s = StatusRegister::from(0b1010_0101);
    assert!(s.zyx_overrun() && !s.z_overrun() && s.y_overrun() && !s.x_overrun());
    assert!(!s.zyx_da() && s.z_da() && !s.y_da() && s.x_da());

    let c3 = ControlRegister3::from(0b1001_0110);
    assert!(c3.i1int1() && !c3.i1boot() && !c3.int1_low() && c3.open_drain());
    assert!(!c3.i2drdy() && c3.i2wtm() && c3.i2orun() && !c3.i2empty());

    let c4 = ControlRegister4::from(0b1101_0001);
    assert!(c4.block_data_update() && c4.big_endian() && c4.spi_serial_3wire());
    assert_eq!(c4.full_scale(), Sensitivity::D500);

    let c5 = ControlRegister5::from(0b0101_1001);
    assert!(!c5.boot() && c5.fifo_enable() && c5.hpen());
    assert_eq!((c5.int1_sel(), c5.out_sel()), (0b10, 0b01));

    let cfg = Int1ConfigurationRegister::from(0b1001_0110);
    assert!(cfg.aoi() && !cfg.lir() && !cfg.zhie() && cfg.zlie());
    assert!(!cfg.yhie() && cfg.ylie() && cfg.xhie() && !cfg.xlie());

    let src = Int1SourceRegisterA::from(0b0110_1001);
    assert!(src.ia() && src.z_high() && !src.z_low() && src.y_high());
    assert!(!src.y_low() && !src.x_high() && src.x_low());
}

/// Checks which registers are readable and writable.
#[test]
fn readable_and_writable_bounds() {
    fn readable<R: ReadableRegister>() {}
    fn writable<R: WritableRegister>() {}
    readable::<WhoAmI>();
    readable::<FifoControlRegister>();
    readable::<OutXLow>();
    writable::<FifoControlRegister>();
    writable::<ControlRegister1>();
}
