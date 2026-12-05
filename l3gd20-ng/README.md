# STMicroelectronics L3GD20 Driver

[![Crates.io][crates-image]][crates-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![Coverage][codecov-image]][codecov-link]
[![Safety Dance][safety-image]][safety-link]
[![MSRV][msrv-image]][crates-link]
[![EUPL 1.2 licensed][license-eupl-image]][license-eupl-link]
[![Apache 2.0 licensed][license-apache-image]][license-apache-link]
[![MIT licensed][license-mit-image]][license-mit-link]

> A platform-agnostic `no_std` driver for the STMicroelectronics L3GD20 gyroscope on SPI,
> blocking and async.

The sensor is discontinued, and documentation is scarce. Owners of an STM32F3 Discovery board
can still use this crate.

With `spi` from your HAL (not runnable here, as it needs the hardware):

```rust,ignore
use l3gd20_ng::L3GD20SPI;

let mut gyro = L3GD20SPI::new(spi)?;   // all axes on, 95 Hz, ±250 °/s
assert!(gyro.identify()?);
let data = gyro.data_raw()?;           // temperature, freshness and the three axes
```

The `async` feature adds the same API on `embedded-hal-async` in `l3gd20_ng::asynch`, for
Embassy and other executors. `read_register`, `write_register` and `modify_register` give
typed access to every register of [`l3gd20-registers`](https://crates.io/crates/l3gd20-registers).

## Platforms

The driver needs only the `embedded-hal` 1.0 `SpiDevice` trait. It does not allocate and does
not use atomics. CI builds it for Cortex-M0+ (`thumbv6m-none-eabi`), Cortex-M4F
(`thumbv7em-none-eabihf`) and RISC-V (`riscv32imc-unknown-none-elf`). The `SpiDevice` owns the
chip select; to share the bus, use `embedded-hal-bus`, or `embassy-embedded-hal::shared_bus`
for the async driver.

## Features

| Feature | Default | Effect |
|---------|---------|--------|
| `async` | off | Adds the async driver in `l3gd20_ng::asynch`, on `embedded-hal-async` |
| `defmt` | off | Implements `defmt::Format` for all public types |

## MSRV

Rust 1.85. Raising it is not a breaking change; the changelog names it.

## License

Copyright © 2024–2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/l3gd20/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/l3gd20/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/l3gd20/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)

## Contributing

See [CONTRIBUTING.md](https://github.com/sunsided/l3gd20/blob/main/CONTRIBUTING.md). Unless you
explicitly state otherwise, any contribution intentionally submitted for inclusion in this work
by you shall be triple licensed as above, without any additional terms or conditions. We abide
by the [Contributor Covenant](https://contributor-covenant.org) and ask that you do as well.

[crates-image]: https://img.shields.io/crates/v/l3gd20-ng
[crates-link]: https://crates.io/crates/l3gd20-ng
[docs-image]: https://docs.rs/l3gd20-ng/badge.svg
[docs-link]: https://docs.rs/l3gd20-ng/
[build-image]: https://github.com/sunsided/l3gd20/actions/workflows/ci.yml/badge.svg
[build-link]: https://github.com/sunsided/l3gd20/actions/workflows/ci.yml
[codecov-image]: https://codecov.io/gh/sunsided/l3gd20/graph/badge.svg
[codecov-link]: https://codecov.io/gh/sunsided/l3gd20
[safety-image]: https://img.shields.io/badge/unsafe-forbidden-success.svg
[safety-link]: https://github.com/rust-secure-code/safety-dance/
[msrv-image]: https://img.shields.io/crates/msrv/l3gd20-ng
[license-eupl-image]: https://img.shields.io/badge/license-EUPL_1.2-blue.svg
[license-eupl-link]: https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12
[license-apache-image]: https://img.shields.io/badge/license-Apache_2.0-blue.svg
[license-apache-link]: https://www.apache.org/licenses/LICENSE-2.0
[license-mit-image]: https://img.shields.io/badge/license-MIT-blue.svg
[license-mit-link]: https://opensource.org/licenses/MIT
