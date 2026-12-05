//! Async driver on `embedded-hal-async`, for Embassy and other async executors.
//!
//! Mirrors the blocking [`L3GD20SPI`](crate::L3GD20SPI). Both are generated from the same
//! source.
//!
//! ```
//! # let chip = core::cell::RefCell::new(l3gd20_sim::L3gd20Model::new());
//! # let spi = l3gd20_sim::FakeSpi::new(&chip);
//! use l3gd20_ng::asynch::L3GD20SPI;
//! # embassy_futures::block_on(async {
//!
//! // With Embassy: an `SpiDevice` from `embassy-embedded-hal` on an async SPI bus.
//! let mut gyro = L3GD20SPI::new(spi).await?;
//! assert!(gyro.identify().await?);
//! let rate = gyro.xyz_raw().await?;
//! # Ok::<(), l3gd20_ng::Error<embedded_hal::spi::ErrorKind>>(())
//! # }).unwrap();
//! ```
//!
//! ## Cancellation
//!
//! Every method is safe to drop between bus transfers. A dropped [`L3GD20SPI::reset`] or
//! [`L3GD20SPI::new`] leaves the device partly configured: call [`L3GD20SPI::reset`] again.

crate::driver::define_driver!(
    embedded_hal_async::spi::SpiDevice,
    "Async SPI driver for the STMicroelectronics L3GD20 gyroscope, on an \
     [`embedded_hal_async::spi::SpiDevice`].",
    [async],
    [.await]
);
