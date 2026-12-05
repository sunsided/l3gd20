//! Checks the combination of the output bytes into axis values.

use l3gd20_registers::*;

/// Checks that the low and high bytes combine into two's complement values.
#[test]
fn combines_low_and_high_bytes() {
    let (lo, hi) = (OutXLow::from(0x34), OutXHigh::from(0xF2));
    assert_eq!(lo + hi, i16::from_be_bytes([0xF2, 0x34]));
    assert_eq!(hi + lo, i16::from_be_bytes([0xF2, 0x34]));
    assert_eq!(OutYLow::from(0xFF) + OutYHigh::from(0x7F), i16::MAX);
    assert_eq!(OutZLow::from(0x00) + OutZHigh::from(0x80), i16::MIN);
}
