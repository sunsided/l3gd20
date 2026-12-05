//! Types used in the Gyroscope registers.

/// Gyroscope Output Data Rate
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum OutputDataRate {
    /// 95 Hz (`0b00`)
    Hz95 = 0b00,
    /// 190 Hz(`0b01`)
    Hz190 = 0b01,
    /// 380 Hz(`0b10`)
    Hz380 = 0b10,
    /// 760 Hz(`0b11`)
    Hz760 = 0b11,
}

impl OutputDataRate {
    /// Converts the value into an `u8`.
    #[must_use]
    #[expect(
        clippy::as_conversions,
        reason = "a fieldless repr(u8) enum: the cast reads the discriminant, which is the field value"
    )]
    pub const fn into_bits(self) -> u8 {
        self as u8
    }

    /// Decodes the two field bits. Ignores the bits above them.
    pub(crate) const fn from_bits(value: u8) -> Self {
        match value & 0b11 {
            0b00 => OutputDataRate::Hz95,
            0b01 => OutputDataRate::Hz190,
            0b10 => OutputDataRate::Hz380,
            // Only 0b11 is left once the two field bits are masked.
            _ => OutputDataRate::Hz760,
        }
    }
}

/// Bandwidth
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Bandwidth {
    /// Selects the narrowest filter bandwidth.
    ///
    /// * 12.5 at 95 Hz ([`OutputDataRate::Hz95`])
    /// * 12.5 at 190 Hz ([`OutputDataRate::Hz190`])
    /// * 20 at 380 Hz ([`OutputDataRate::Hz380`])
    /// * 30 at 760 Hz ([`OutputDataRate::Hz760`])
    ///
    /// Rate noise density: 0.03 dps/√Hz
    Narrowest = 0b00,
    /// Selects a narrow filter bandwidth.
    ///
    /// * 25 at 95 Hz ([`OutputDataRate::Hz95`])
    /// * 25 at 190 Hz ([`OutputDataRate::Hz190`])
    /// * 25 at 380 Hz ([`OutputDataRate::Hz380`])
    /// * 35 at 760 Hz ([`OutputDataRate::Hz760`])
    ///
    /// Rate noise density: 0.03 dps/√Hz
    Narrow = 0b01,
    /// Selects a medium filter bandwidth.
    ///
    /// * 25 at 95 Hz ([`OutputDataRate::Hz95`])
    /// * 50 at 190 Hz ([`OutputDataRate::Hz190`])
    /// * 50 at 380 Hz ([`OutputDataRate::Hz380`])
    /// * 50 at 760 Hz ([`OutputDataRate::Hz760`])
    ///
    /// Rate noise density: 0.03 dps/√Hz
    Medium = 0b10,
    /// Selects a wide filter bandwidth.
    ///
    /// * 25 at 95 Hz ([`OutputDataRate::Hz95`])
    /// * 70 at 190 Hz ([`OutputDataRate::Hz190`])
    /// * 100 at 380 Hz ([`OutputDataRate::Hz380`])
    /// * 100 at 760 Hz ([`OutputDataRate::Hz760`])
    ///
    /// Rate noise density: 0.03 dps/√Hz
    Wide = 0b11,
}

impl Bandwidth {
    /// Determines the bandwidth in Hertz at the given output data rate.
    #[must_use]
    pub fn hz_at(&self, odr: OutputDataRate) -> f32 {
        match self {
            Bandwidth::Narrowest => match odr {
                OutputDataRate::Hz95 | OutputDataRate::Hz190 => 12.5,
                OutputDataRate::Hz380 => 20.0,
                OutputDataRate::Hz760 => 30.0,
            },
            Bandwidth::Narrow => match odr {
                OutputDataRate::Hz95 | OutputDataRate::Hz190 | OutputDataRate::Hz380 => 25.0,
                OutputDataRate::Hz760 => 35.0,
            },
            Bandwidth::Medium => match odr {
                OutputDataRate::Hz95 => 25.0,
                OutputDataRate::Hz190 | OutputDataRate::Hz380 | OutputDataRate::Hz760 => 50.0,
            },
            Bandwidth::Wide => match odr {
                OutputDataRate::Hz95 => 25.0,
                OutputDataRate::Hz190 => 70.0,
                OutputDataRate::Hz380 | OutputDataRate::Hz760 => 100.0,
            },
        }
    }

    /// Determines the square root of the bandwidth at the given output data rate.
    ///
    /// This factor plays a role in determining the rate noise density. For the L3GD20,
    /// the rate noise density is 0.03 dps/√Hz, so multiplying 0.03 with this result
    /// gives an effective value.
    #[must_use]
    pub fn sqrt_hz_at(&self, odr: OutputDataRate) -> f32 {
        match self {
            Bandwidth::Narrowest => match odr {
                OutputDataRate::Hz95 | OutputDataRate::Hz190 => 3.535_534, // √(12.5 Hz)
                OutputDataRate::Hz380 => 4.472_136,                        // √(20.0 Hz)
                OutputDataRate::Hz760 => 5.477_226,                        // √(30.0 Hz)
            },
            Bandwidth::Narrow => match odr {
                OutputDataRate::Hz95 | OutputDataRate::Hz190 | OutputDataRate::Hz380 => 5.0, // √(25.0 Hz)
                OutputDataRate::Hz760 => 5.916_08, // √(35.0 Hz)
            },
            Bandwidth::Medium => match odr {
                OutputDataRate::Hz95 => 5.0, // √(25.0 Hz)
                OutputDataRate::Hz190 | OutputDataRate::Hz380 | OutputDataRate::Hz760 => 7.071_068, // √(50.0 Hz)
            },
            Bandwidth::Wide => match odr {
                OutputDataRate::Hz95 => 5.0,                           // √(25.0 Hz)
                OutputDataRate::Hz190 => 8.366_6,                      // √(70.0 Hz)
                OutputDataRate::Hz380 | OutputDataRate::Hz760 => 10.0, // √(100.0 Hz)
            },
        }
    }

    /// Converts the value into an `u8`.
    #[must_use]
    #[expect(
        clippy::as_conversions,
        reason = "a fieldless repr(u8) enum: the cast reads the discriminant, which is the field value"
    )]
    pub const fn into_bits(self) -> u8 {
        self as u8
    }

    /// Decodes the two field bits. Ignores the bits above them.
    pub(crate) const fn from_bits(value: u8) -> Self {
        match value & 0b11 {
            0b00 => Bandwidth::Narrowest,
            0b01 => Bandwidth::Narrow,
            0b10 => Bandwidth::Medium,
            // Only 0b11 is left once the two field bits are masked.
            _ => Bandwidth::Wide,
        }
    }
}

/// High-pass filter mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum HighpassFilterMode {
    /// Normal mode (reset reading `HP_RESET_FILTER`)
    NormalModeResetFilter = 0b00,
    /// Reference signal for filtering
    ReferenceSignal = 0b01,
    /// Normal mode
    NormalMode = 0b10,
    /// Autoreset on interrupt event
    AutoresetOnInterrupt = 0b11,
}

impl HighpassFilterMode {
    /// Converts the value into an `u8`.
    #[must_use]
    #[expect(
        clippy::as_conversions,
        reason = "a fieldless repr(u8) enum: the cast reads the discriminant, which is the field value"
    )]
    pub const fn into_bits(self) -> u8 {
        self as u8
    }

    /// Decodes the two field bits. Ignores the bits above them.
    pub(crate) const fn from_bits(value: u8) -> Self {
        match value & 0b11 {
            0b00 => HighpassFilterMode::NormalModeResetFilter,
            0b01 => HighpassFilterMode::ReferenceSignal,
            0b10 => HighpassFilterMode::NormalMode,
            // Only 0b11 is left once the two field bits are masked.
            _ => HighpassFilterMode::AutoresetOnInterrupt,
        }
    }
}

/// Gyroscope sensitivity (full scale selection).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Sensitivity {
    /// # 250 dps
    ///
    /// This is usually the most appropriate setting for human interaction applications.
    /// It provides a good balance between sensitivity and range, capturing fine movements with
    /// sufficient detail. Most human motions, including head movements and hand gestures,
    /// fall well within this range.
    ///
    /// ## Resolution and error
    /// 8.75 mdps/digit; ±10 dps at zero-rate level
    D250 = 0b00,

    /// # 500 dps
    ///
    /// This setting is used if there are slightly faster motions involved. It offers a wider
    /// range at the expense of some resolution but still captures typical human movements effectively.
    ///
    /// ## Resolution and error
    /// 17.50 mdps/digit; ±15 dps at zero-rate level
    D500 = 0b01,

    /// # 2000 dps
    ///
    /// This is generally too high for most human interaction applications. It is suitable for
    /// high-speed rotational measurements, such as those found in fast-spinning objects or certain
    /// industrial applications.
    ///
    /// ## Resolution and error
    /// 70 mdps/digit; ±75 dps at zero-rate level
    D2000 = 0b10,

    /// Same as [`Sensitivity::D2000`]
    D2000_11 = 0b11,
}

impl Sensitivity {
    /// Converts the value into an `u8`.
    #[must_use]
    #[expect(
        clippy::as_conversions,
        reason = "a fieldless repr(u8) enum: the cast reads the discriminant, which is the field value"
    )]
    pub const fn into_bits(self) -> u8 {
        self as u8
    }

    /// Decodes the two field bits. Ignores the bits above them.
    pub(crate) const fn from_bits(value: u8) -> Self {
        match value & 0b11 {
            0b00 => Sensitivity::D250,
            0b01 => Sensitivity::D500,
            0b10 => Sensitivity::D2000,
            // Only 0b11 is left once the two field bits are masked.
            _ => Sensitivity::D2000_11,
        }
    }
}

/// FIFO mode configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum FifoMode {
    /// Bypass mode (`0b000`)
    ///
    /// Bypass the FIFO and store data directly in the output registers.
    Bypass = 0b000,
    /// FIFO mode (`0b001`)
    FIFO = 0b001,
    /// Stream mode (`0b010`)
    Stream = 0b010,
    /// Stream-to-FIFO mode (`0b011`)
    StreamToFifo = 0b011,
    /// Bypass-to-Stream mode (`0b100`)
    BypassToStream = 0b100,
}

impl FifoMode {
    /// Converts the value into an `u8`.
    #[must_use]
    #[expect(
        clippy::as_conversions,
        reason = "a fieldless repr(u8) enum: the cast reads the discriminant, which is the field value"
    )]
    pub const fn into_bits(self) -> u8 {
        self as u8
    }

    /// Decodes the mode, or returns `None` for the reserved patterns `0b101` to `0b111`.
    #[must_use]
    pub const fn try_from_bits(value: u8) -> Option<Self> {
        match value {
            0b000 => Some(FifoMode::Bypass),
            0b001 => Some(FifoMode::FIFO),
            0b010 => Some(FifoMode::Stream),
            0b011 => Some(FifoMode::StreamToFifo),
            0b100 => Some(FifoMode::BypassToStream),
            _ => None,
        }
    }
}

/// A [`FifoControlRegister`](crate::FifoControlRegister) value holds a reserved FIFO mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct InvalidFifoMode(pub(crate) u8);

impl InvalidFifoMode {
    /// The raw three mode bits, `0b101` to `0b111`.
    #[must_use]
    pub const fn mode(&self) -> u8 {
        self.0
    }
}

impl core::fmt::Display for InvalidFifoMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "reserved FIFO mode {:#05b}", self.0)
    }
}

impl core::error::Error for InvalidFifoMode {}
