//! The serial driver (`dev_ser.h`).

use trs_types::{UW, W};

/// RW: Communication mode
pub const TDN_SER_MODE: W = -100;
/// RW: Communication Speed
pub const TDN_SER_SPEED: W = -101;
/// RW: Send timeout
pub const TDN_SER_SNDTMO: W = -102;
/// RW: Receive timeout
pub const TDN_SER_RCVTMO: W = -103;
/// R-: Communication Error
pub const TDN_SER_COMERR: W = -104;
/// -W: Send Break (a value other than 0 sends one)
pub const TDN_SER_BREAK: W = -105;

/// Receive buffer over flow
pub const DEV_SER_ERR_ROVR: UW = 0x0000_0080;
