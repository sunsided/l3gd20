//! Exhaustive checks of the field types: every register byte decodes, and encoding the decoded
//! value gives back the field bits. A read followed by a write back never changes a register.

use l3gd20_registers::{ControlRegister1, ControlRegister2, ControlRegister4};

/// Checks every byte of the registers with field enums.
#[test]
fn field_enums_round_trip_every_byte() {
    for byte in u8::MIN..=u8::MAX {
        let ctrl1 = ControlRegister1::from(byte);
        assert_eq!(
            ctrl1.output_data_rate().into_bits(),
            byte >> 6_u8,
            "DR of {byte:#04x}"
        );
        assert_eq!(
            ctrl1.bandwidth().into_bits(),
            (byte >> 4_u8) & 0b11,
            "BW of {byte:#04x}"
        );

        let ctrl2 = ControlRegister2::from(byte);
        assert_eq!(
            ctrl2.hpm().into_bits(),
            (byte >> 4_u8) & 0b11,
            "HPM of {byte:#04x}"
        );

        let ctrl4 = ControlRegister4::from(byte);
        assert_eq!(
            ctrl4.full_scale().into_bits(),
            (byte >> 4_u8) & 0b11,
            "FS of {byte:#04x}"
        );

        let rewritten = ctrl1
            .with_output_data_rate(ctrl1.output_data_rate())
            .with_bandwidth(ctrl1.bandwidth());
        assert_eq!(
            u8::from(rewritten),
            byte,
            "CTRL_REG1 write back of {byte:#04x}"
        );
    }
}
