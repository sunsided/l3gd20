# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/).

## [Unreleased]

## [0.3.0](https://github.com/sunsided/l3gd20/compare/v0.2.0...v0.3.0) - 2026-12-05

### Added

- Async driver `asynch::L3GD20SPI` on `embedded-hal-async`, behind the new `async` feature. It
  has the same methods as the blocking driver; one macro generates both.
- `L3GD20SPI` implements `Debug`.

### Changed

- [**breaking**] Rename `SensorData` to `Sample` and `Reading<T>` to `ChannelValue<T>`, following
  the drivers glossary: a sample is all channels at one instant, a channel value is one channel's
  value with its freshness.
- [**breaking**] Uses `l3gd20-registers` with `hardware-registers` 0.5.0 (the next breaking
  `l3gd20-registers` release). Generic code that reads `REGISTER_ADDRESS` needs
  `hardware_registers::Register` in scope.
- Releases use release-plz instead of cargo-release; CI runs the pedantic and safety-critical
  lint profile of the driver family.
- The repository is a workspace with `l3gd20-registers` and the new, unpublished `l3gd20-sim`
  behavioral model. The driver tests and the fuzz target run against that model.

## [0.2.0] - 2026-11-15

[0.2.0]: https://github.com/sunsided/l3gd20/releases/tag/v0.2.0

### Added

- `Error` combines SPI errors with `Error::InvalidFifoMode` for reserved FIFO modes. It is
  `#[non_exhaustive]` and implements `Display` and `core::error::Error`.
- `L3GD20SPI::release` returns the SPI device.

### Changed

- [**breaking**] Ported to `embedded-hal` 1.0. `L3GD20SPI` takes an `SpiDevice`, which owns
  the chip select; the `chip-select` dependency is gone.
- [**breaking**] All methods return `Error<SPI::Error>` instead of the SPI error.
- [**breaking**] Uses [`l3gd20-registers`] version `0.3.0`. `read_register` and
  `modify_register` require `ReadableRegister`.
- [**breaking**] Edition 2024; the MSRV is now Rust 1.85.
- Updated `defmt` to 1.0.

### Removed

- [**breaking**] `wrapper::refcell::RefCellSPI`. Use the `SpiDevice` implementations of
  `embedded-hal-bus` to share a bus.

### Fixed

- `SensorData::fresh` and `SensorData::fresh_or_overrun` now require all axes;
  `SensorData::overrun` reports whether any axis overran.
- [**breaking**] `temp_raw` and `SensorData::temperature` are `i8`. The register holds a
  two's complement value, so negative readings appeared as values above 127.
- `Characteristics::rate_noise_density` was five times too high at 380 Hz with
  `Bandwidth::Narrow`.

## [0.1.0] - 2024-07-06

[0.1.0]: https://github.com/sunsided/l3gd20/releases/tag/v0.1.0

### Added

- Initial release.
- Uses [`l3gd20-registers`] version `0.2.0` for register mapping.
- Added `Characteristics` type for obtaining sensor characteristics from
  the current configuration.
- Added `xyz_raw`, `temp_raw` and `data_raw` to obtain data individually.

## [0.1.0-alpha.1] - 2024-07-05

[0.1.0-alpha.1]: https://github.com/sunsided/l3gd20/releases/tag/v0.1.0-alpha.1

### Added

- Initial release.

[`l3gd20-registers`]: https://crates.io/crates/l3gd20-registers
