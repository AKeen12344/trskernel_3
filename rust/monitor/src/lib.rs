//! The debug monitor: T-Monitor compatible console calls (was `lib/libtm/`).
//!
//! The calls move bytes through `tm_snd_dat()` and `tm_rcv_dat()`, which the
//! board supplies, along with `tm_com_init()`.

#![no_std]

#[cfg(use_tmonitor)]
mod console;
#[cfg(use_tmonitor)]
mod printf;
