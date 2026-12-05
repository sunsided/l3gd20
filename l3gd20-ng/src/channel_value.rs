//! Channel values that carry their freshness.

use core::ops::{Deref, DerefMut};

/// The value of one channel (one axis) together with its freshness.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChannelValue<T> {
    /// The value is stale.
    Stale(T),
    /// The value is recent.
    Fresh(T),
    /// New data was written before old data was read.
    Overrun(T),
}

impl<T> Deref for ChannelValue<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        match self {
            ChannelValue::Stale(x) | ChannelValue::Fresh(x) | ChannelValue::Overrun(x) => x,
        }
    }
}

impl<T> DerefMut for ChannelValue<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            ChannelValue::Stale(x) | ChannelValue::Fresh(x) | ChannelValue::Overrun(x) => x,
        }
    }
}

impl<T> ChannelValue<T> {
    /// Maps a value.
    pub(crate) fn map(value: T, fresh: bool, overrun: bool) -> Self {
        if overrun {
            Self::Overrun(value)
        } else if fresh {
            Self::Fresh(value)
        } else {
            Self::Stale(value)
        }
    }

    /// Creates a stale value.
    #[must_use]
    pub fn new_stale(value: T) -> Self {
        Self::Stale(value)
    }

    /// Creates a fresh value.
    #[must_use]
    pub fn new_fresh(value: T) -> Self {
        Self::Fresh(value)
    }

    /// Creates a fresh value.
    #[must_use]
    pub fn new_overrun(value: T) -> Self {
        Self::Overrun(value)
    }

    /// Consumes self and returns the inner value.
    #[must_use]
    pub fn into_inner(self) -> T {
        match self {
            ChannelValue::Stale(x) | ChannelValue::Fresh(x) | ChannelValue::Overrun(x) => x,
        }
    }

    /// Indicates whether this is a stale value.
    #[must_use]
    pub fn stale(&self) -> bool {
        matches!(self, ChannelValue::Stale(_))
    }

    /// Indicates whether this is a fresh value.
    #[must_use]
    pub fn fresh(&self) -> bool {
        matches!(self, ChannelValue::Fresh(_))
    }

    /// Indicates whether this is a fresh or an overrun value.
    #[must_use]
    pub fn fresh_or_overrun(&self) -> bool {
        self.fresh() || self.overrun()
    }

    /// Indicates whether this is an overrun value.
    #[must_use]
    pub fn overrun(&self) -> bool {
        matches!(self, ChannelValue::Overrun(_))
    }
}
