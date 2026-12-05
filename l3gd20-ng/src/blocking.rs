//! Blocking driver on `embedded-hal`.

crate::driver::define_driver!(
    embedded_hal::spi::SpiDevice,
    "Blocking SPI driver for the STMicroelectronics L3GD20 gyroscope, on an \
     [`embedded_hal::spi::SpiDevice`].",
    [],
    []
);
