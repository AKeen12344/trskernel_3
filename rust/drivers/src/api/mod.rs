//! What applications use to talk to the drivers. The headers in
//! `device/include/` are generated from these files and the `dev_*` functions.

pub mod i2c;
pub mod ser;
pub mod ser_mode_stm32l4;
