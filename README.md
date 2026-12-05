# STMicroelectronics L3GD20 Gyroscope

> Platform-agnostic Rust support for the STMicroelectronics L3GD20 three-axis gyroscope.

| Crate | Description |
|-------|-------------|
| [`l3gd20-registers`](https://github.com/sunsided/l3gd20/tree/main/l3gd20-registers) | A typed map of the L3GD20's I²C/SPI registers. |
| [`l3gd20-ng`](https://github.com/sunsided/l3gd20/tree/main/l3gd20-ng) | An `embedded-hal` 1.0 SPI driver (blocking and async). |
| [`l3gd20-sim`](https://github.com/sunsided/l3gd20/tree/main/l3gd20-sim) | A behavioral model of the chip for tests (not published). |

The sensor is discontinued, and documentation is scarce. Owners of an STM32F3 Discovery board
can still use these crates.

## Emulation

The behavioral model in `l3gd20-sim` answers I²C and SPI transfers as the chip does. The host
tests and the fuzz target of the driver run against it through `fake-bus`.

## Code of Conduct

We abide by the [Contributor Covenant](https://contributor-covenant.org) and ask that you do as
well. See [CONTRIBUTING.md](https://github.com/sunsided/l3gd20/blob/main/CONTRIBUTING.md).

## License

Copyright © 2024–2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/l3gd20/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/l3gd20/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/l3gd20/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)

This work includes parts of Jorge Aparicio's [l3gd20](https://github.com/japaric/l3gd20) crate,
made available under MIT and Apache 2.0 licenses.
