//! Tests of the value types: formatting and freshness.

use l3gd20_ng::{I16x3, Sample};
use l3gd20_registers::StatusRegister;

/// Checks that `I16x3` prints as a tuple.
#[test]
fn i16x3_debug() {
    let value = I16x3 {
        x: 10,
        y: 20,
        z: 30,
    };
    test_format::assert_debug_fmt!(value, "(10, 20, 30)");
}

/// Checks that freshness and overrun cover all axes.
#[test]
fn freshness_covers_all_axes() {
    // Status: X and Y have new data, Z does not; Y overran.
    let status = StatusRegister::from(0b0010_0011);
    let data = Sample::new(0, 1, 2, 3, status);
    assert!(data.x.fresh() && data.y.overrun() && data.z.stale());
    assert!(data.stale());
    assert!(!data.fresh());
    assert!(!data.fresh_or_overrun());
    assert!(data.overrun());

    let data = Sample::new(0, 1, 2, 3, StatusRegister::from(0b0000_0111));
    assert!(data.fresh() && data.fresh_or_overrun());
    assert!(!data.stale() && !data.overrun());
}
