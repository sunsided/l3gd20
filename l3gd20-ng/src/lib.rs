//! # STMicroelectronics L3GD20 driver
//!
//! A platform-agnostic `no_std` driver for the STMicroelectronics L3GD20 three-axis
//! gyroscope on SPI, built on [`embedded-hal`] 1.0 and the [`hardware-registers`] traits.
//! Enable the `async` feature for the same driver on [`embedded-hal-async`] in `asynch`.
//!
//! The sensor is discontinued, and documentation is scarce. Owners of an STM32F3 Discovery
//! board can still use this crate.
//!
//! ## Example
//!
//! ```
//! # let chip = core::cell::RefCell::new(l3gd20_sim::L3gd20Model::new());
//! # let spi = l3gd20_sim::FakeSpi::new(&chip);
//! use l3gd20_ng::L3GD20SPI;
//!
//! // `spi` is an `embedded_hal::spi::SpiDevice`, for example an `ExclusiveDevice` from
//! // `embedded-hal-bus` with the chip select pin.
//! let mut gyro = L3GD20SPI::new(spi)?;
//! assert!(gyro.identify()?);
//! let rate = gyro.xyz_raw()?;
//! # Ok::<(), l3gd20_ng::Error<embedded_hal::spi::ErrorKind>>(())
//! ```
//!
//! ## Bring-up
//!
//! [`L3GD20SPI::new`] writes a known configuration before it returns the driver:
//!
//! ```mermaid
//! flowchart LR
//!     ctrl1[CTRL_REG1<br/>power up, XYZ, 95 Hz] --> ctrl23[CTRL_REG2, CTRL_REG3<br/>filter, interrupts off]
//!     ctrl23 --> ctrl4[CTRL_REG4<br/>±250 °/s]
//!     ctrl4 --> boot[CTRL_REG5<br/>boot, then clear]
//! ```
//!
//! ## Platforms
//!
//! The driver needs only an SPI device, through the `embedded-hal` 1.0 traits. It does not
//! allocate and does not use atomics, so it runs on every target with `core`, including
//! Cortex-M0+ and RISC-V without atomics.
//!
//! | Platform | Driver | Bus |
//! |----------|--------|-----|
//! | Bare-metal HALs: `stm32f3xx-hal`, `esp-hal`, `rp2040-hal`, `nrf-hal` | [`L3GD20SPI`] | The HAL's blocking SPI device |
//! | Embassy: `embassy-stm32`, `embassy-rp`, `embassy-nrf`, `esp-hal` in async mode | `asynch::L3GD20SPI` | The async SPI device |
//! | Linux, such as a Raspberry Pi: `linux-embedded-hal` | [`L3GD20SPI`] | `SpidevDevice` |
//!
//! The `SpiDevice` owns the chip select. To share the bus with other devices, pass a bus
//! device from `embedded-hal-bus` or, for the async driver, from
//! `embassy-embedded-hal::shared_bus`. [`L3GD20SPI::release`] returns the device.
//!
//! [`embedded-hal`]: https://crates.io/crates/embedded-hal
//! [`embedded-hal-async`]: https://crates.io/crates/embedded-hal-async
//! [`hardware-registers`]: https://crates.io/crates/hardware-registers

#![no_std]
#![forbid(unsafe_code)]
// Enables the `doc_cfg` feature when the `docsrs` configuration attribute is defined.
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "async")]
#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
pub mod asynch;
mod blocking;
mod channel_value;
mod characteristics;
mod driver;
mod error;
mod i16x3;
mod sample;
#[cfg(kani)]
mod verification;

/// Doctests for the code examples in README.md (not part of the API).
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme_doctests {}

pub use blocking::L3GD20SPI;
pub use channel_value::ChannelValue;
pub use characteristics::Characteristics;
pub use error::Error;
pub use i16x3::I16x3;
pub use sample::Sample;
