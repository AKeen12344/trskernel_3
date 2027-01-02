//! Device drivers (was `device/`).
//!
//! The sample drivers for the STM32L4 are built when `USE_SDEV_DRV` and their
//! `DEVCNF_USE_*` switch in `config/config_device.h` are on. An application
//! calls their `dev_init_*` itself.

#![no_std]
#![allow(non_camel_case_types)]

pub mod api;
pub mod msdrvif;

#[cfg(all(target_arch = "arm", use_sdev_drv, devcnf_use_adc))]
mod adc;
#[cfg(all(
    target_arch = "arm",
    use_sdev_drv,
    any(devcnf_use_ser, devcnf_use_iic, devcnf_use_adc)
))]
mod common;
#[cfg(all(target_arch = "arm", use_sdev_drv, devcnf_use_iic))]
mod i2c;
#[cfg(all(target_arch = "arm", use_sdev_drv, devcnf_use_ser))]
mod ser;
