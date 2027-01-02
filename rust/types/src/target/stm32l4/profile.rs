// The constants of include/sys/sysdepend/cpu/stm32l4/profile.h, which tools/gen_headers.py writes from this file.

/// Support of I/O port access
pub const TK_SUPPORT_IOPORT: bool = true;
/// Support of physical timer
#[cfg(use_ptmr)]
pub const TK_SUPPORT_PTIMER: bool = true;
/// Maximum number of physical timers.
#[cfg(use_ptmr)]
pub const TK_MAX_PTIMER: i32 = 4;
/// Support of physical timer
#[cfg(not(use_ptmr))]
pub const TK_SUPPORT_PTIMER: bool = false;
/// Maximum number of physical timers.
#[cfg(not(use_ptmr))]
pub const TK_MAX_PTIMER: i32 = 0;
