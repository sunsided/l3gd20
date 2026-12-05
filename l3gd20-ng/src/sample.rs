//! The decoded output registers.

use crate::{ChannelValue, I16x3};
use l3gd20_registers::StatusRegister;

/// Sensor data.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Sample {
    /// The temperature
    pub temperature: i8,
    /// The X-axis value.
    pub x: ChannelValue<i16>,
    /// The Y-axis value.
    pub y: ChannelValue<i16>,
    /// The Z-axis value.
    pub z: ChannelValue<i16>,
}

impl Sample {
    /// Maps channel values into a [`Sample`] structure.
    pub fn new<S>(temperature: i8, x: i16, y: i16, z: i16, status: S) -> Self
    where
        S: core::borrow::Borrow<StatusRegister>,
    {
        let status = status.borrow();
        Self {
            temperature,
            x: ChannelValue::map(x, status.x_da(), status.x_overrun()),
            y: ChannelValue::map(y, status.y_da(), status.y_overrun()),
            z: ChannelValue::map(z, status.z_da(), status.z_overrun()),
        }
    }

    /// Indicates whether any channel value is stale.
    #[must_use]
    pub fn stale(&self) -> bool {
        self.x.stale() || self.y.stale() || self.z.stale()
    }

    /// Indicates whether all channel values are fresh.
    #[must_use]
    pub fn fresh(&self) -> bool {
        self.x.fresh() && self.y.fresh() && self.z.fresh()
    }

    /// Indicates whether all channel values are fresh or overrun.
    #[must_use]
    pub fn fresh_or_overrun(&self) -> bool {
        self.x.fresh_or_overrun() && self.y.fresh_or_overrun() && self.z.fresh_or_overrun()
    }

    /// Indicates whether any channel value is an overrun.
    #[must_use]
    pub fn overrun(&self) -> bool {
        self.x.overrun() || self.y.overrun() || self.z.overrun()
    }
}

impl From<Sample> for I16x3 {
    fn from(value: Sample) -> Self {
        Self {
            x: *value.x,
            y: *value.y,
            z: *value.z,
        }
    }
}
