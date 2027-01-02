//! Serial communication modes and errors of the STM32L4
//! (`ser_mode_sysdep.h`).

use trs_types::UW;

/// Word length 7bit
pub const DEV_SER_MODE_7BIT: UW = 0x1000_0000;
/// Word length 8bit
pub const DEV_SER_MODE_8BIT: UW = 0x0000_0000;
/// Stop-bit 1bit
pub const DEV_SER_MODE_1STOP: UW = 0x0000_0000;
/// Stop-bit 2bit
pub const DEV_SER_MODE_2STOP: UW = 0x0000_2000;
/// Parity odd
pub const DEV_SER_MODE_PODD: UW = 0x0000_0600;
/// Parity even
pub const DEV_SER_MODE_PEVEN: UW = 0x0000_0400;
/// Parity none
pub const DEV_SER_MODE_PNON: UW = 0x0000_0000;
/// CTS hard flow control enable
pub const DEV_SER_MODE_CTSEN: UW = 0x0000_8000;
/// RTS hard flow control enable
pub const DEV_SER_MODE_RTSEN: UW = 0x0000_4000;

/// Parity Error
pub const DEV_SER_ERR_PE: UW = 0x0000_0001;
/// Framing Error
pub const DEV_SER_ERR_FE: UW = 0x0000_0002;
/// Start bit noise detection flag
pub const DEV_SER_ERR_NF: UW = 0x0000_0004;
/// Overrun Error
pub const DEV_SER_ERR_OE: UW = 0x0000_0008;
