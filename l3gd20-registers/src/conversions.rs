//! Combines the low and high output bytes into axis values.

use crate::{OutXHigh, OutXLow, OutYHigh, OutYLow, OutZHigh, OutZLow};
use core::ops::Add;

/// Combines the low and high byte of an axis into its two's complement value.
///
/// Assumes the default data order, i.e. [`ControlRegister4::big_endian`](crate::ControlRegister4::big_endian)
/// cleared.
macro_rules! combine_bytes {
    ($low:ident, $high:ident) => {
        /// Combines the low and high byte into the two's complement value.
        ///
        /// Assumes [`ControlRegister4::big_endian`](crate::ControlRegister4::big_endian) is
        /// cleared; with it set, the result is byte-swapped.
        impl Add<$high> for $low {
            type Output = i16;

            fn add(self, hi: $high) -> Self::Output {
                i16::from_le_bytes([self.bits(), hi.bits()])
            }
        }

        /// Combines the high and low byte into the two's complement value.
        ///
        /// Assumes [`ControlRegister4::big_endian`](crate::ControlRegister4::big_endian) is
        /// cleared; with it set, the result is byte-swapped.
        impl Add<$low> for $high {
            type Output = i16;

            fn add(self, lo: $low) -> Self::Output {
                lo.add(self)
            }
        }
    };
}

combine_bytes!(OutXLow, OutXHigh);
combine_bytes!(OutYLow, OutYHigh);
combine_bytes!(OutZLow, OutZHigh);
