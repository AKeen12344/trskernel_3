//! The I2C driver (`dev_i2c.h`).

use trs_types::{SZ, UB, UW, W};

/// Attribute data number of a combined send and receive
pub const TDN_I2C_EXEC: W = -100;

/// Send / receive data type, used with `TDN_I2C_EXEC`
#[repr(C)]
pub struct T_I2C_EXEC {
    /// Address of the device on the bus
    pub sadr: UW,
    pub snd_size: SZ,
    pub snd_data: *mut UB,
    pub rcv_size: SZ,
    pub rcv_data: *mut UB,
}
