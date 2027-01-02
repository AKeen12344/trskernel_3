//! What C and Rust must agree on: types, error codes, constants, structure
//! layouts and the configuration. The names are the C names.

#![no_std]
// The names are those of the C headers and the specification
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

#[cfg(feature = "abi-check")]
mod abi_check {
    // The generated table names this crate as other crates would
    use crate as trs_types;
    include!(env!("TRS_ABI_RS"));
}
mod arch;
mod dbgspt;
mod errno;
mod kernel;
mod primitive;
mod syscall;
mod syslib;
pub mod target;

/// The options, which are set in `config/*.rs`. The build script also makes
/// each `USE_*` and `CHK_*` switch that is on a `cfg` flag.
pub mod config {
    include!(env!("TRS_CONFIG_RS"));
    include!("../../../config/config_func.rs");
    include!("../../../config/config_tm.rs");
    include!("../../../config/config_device.rs");
}

pub use arch::*;
pub use config::*;
pub use dbgspt::*;
pub use errno::*;
pub use kernel::*;
pub use primitive::*;
pub use syscall::*;
pub use syslib::*;
