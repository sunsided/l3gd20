# STMicroelectronics L3GD20 Gyroscope Registers

[![Crates.io][crates-image]][crates-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![Coverage][codecov-image]][codecov-link]
[![Safety Dance][safety-image]][safety-link]
[![MSRV][msrv-image]][crates-link]
[![EUPL 1.2 licensed][license-eupl-image]][license-eupl-link]
[![Apache 2.0 licensed][license-apache-image]][license-apache-link]
[![MIT licensed][license-mit-image]][license-mit-link]

> A typed map of the L3GD20's I²C/SPI-accessible registers.

Each register is a type with its address and named fields, built on
[`hardware-registers`](https://crates.io/crates/hardware-registers). The defaults are the
reset values of the register map.

```rust
use l3gd20_registers::{ControlRegister1, OutputDataRate, RegisterAddress};

let fast = ControlRegister1::new().with_output_data_rate(OutputDataRate::Hz760);
assert_eq!((RegisterAddress::CTRL_REG1.addr(), u8::from(fast)), (0x20, 0xC7));
```

See also the [`l3gd20-ng`](https://crates.io/crates/l3gd20-ng) driver and
[`lsm303dlhc-registers`](https://crates.io/crates/lsm303dlhc-registers).

## Features

| Feature | Default | Effect |
|---------|---------|--------|
| `defmt` | off | Implements `defmt::Format` for all registers and field types |

## MSRV

Rust 1.85. Raising it is not a breaking change; the changelog names it.

## License

Copyright © 2024–2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/l3gd20-registers/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/l3gd20-registers/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/l3gd20-registers/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)

This work includes parts of Jorge Aparicio's [l3gd20](https://github.com/japaric/l3gd20) crate,
made available under MIT and Apache 2.0 licenses.

## Contributing

See [CONTRIBUTING.md](https://github.com/sunsided/l3gd20-registers/blob/main/CONTRIBUTING.md).
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this work by you shall be triple licensed as above, without any additional terms or
conditions. We abide by the [Contributor Covenant](https://contributor-covenant.org) and ask
that you do as well.

[crates-image]: https://img.shields.io/crates/v/l3gd20-registers
[crates-link]: https://crates.io/crates/l3gd20-registers
[docs-image]: https://docs.rs/l3gd20-registers/badge.svg
[docs-link]: https://docs.rs/l3gd20-registers/
[build-image]: https://github.com/sunsided/l3gd20-registers/actions/workflows/ci.yml/badge.svg
[build-link]: https://github.com/sunsided/l3gd20-registers/actions/workflows/ci.yml
[codecov-image]: https://codecov.io/gh/sunsided/l3gd20-registers/graph/badge.svg
[codecov-link]: https://codecov.io/gh/sunsided/l3gd20-registers
[safety-image]: https://img.shields.io/badge/unsafe-forbidden-success.svg
[safety-link]: https://github.com/rust-secure-code/safety-dance/
[msrv-image]: https://img.shields.io/crates/msrv/l3gd20-registers
[license-eupl-image]: https://img.shields.io/badge/license-EUPL_1.2-blue.svg
[license-eupl-link]: https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12
[license-apache-image]: https://img.shields.io/badge/license-Apache_2.0-blue.svg
[license-apache-link]: https://www.apache.org/licenses/LICENSE-2.0
[license-mit-image]: https://img.shields.io/badge/license-MIT-blue.svg
[license-mit-link]: https://opensource.org/licenses/MIT
