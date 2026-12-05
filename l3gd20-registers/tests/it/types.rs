//! Checks the field types: bandwidth tables and FIFO modes.

use l3gd20_registers::{Bandwidth, FifoMode, OutputDataRate};

/// Every output data rate.
const ODRS: [OutputDataRate; 4] = [
    OutputDataRate::Hz95,
    OutputDataRate::Hz190,
    OutputDataRate::Hz380,
    OutputDataRate::Hz760,
];

/// Checks that the square roots match the bandwidths.
#[test]
fn sqrt_hz_matches_hz() {
    for bw in [
        Bandwidth::Narrowest,
        Bandwidth::Narrow,
        Bandwidth::Medium,
        Bandwidth::Wide,
    ] {
        for odr in ODRS {
            let sqrt = bw.sqrt_hz_at(odr);
            assert!(
                (sqrt * sqrt - bw.hz_at(odr)).abs() < 1e-4,
                "{bw:?} at {odr:?}"
            );
        }
    }
}

/// Checks that every FIFO mode encodes back to its bits, and that reserved bits fail.
#[test]
fn fifo_mode_round_trip() {
    for bits in 0..=0b100 {
        assert_eq!(FifoMode::try_from_bits(bits).unwrap().into_bits(), bits);
    }
    for bits in 0b101..=0b111 {
        assert_eq!(FifoMode::try_from_bits(bits), None);
    }
}
