//! System library objects.
//!
//! Mirrors `include/tk/syslib.h`. `tests/abi/abi.py` checks every item here against C.

#[cfg(use_ptmr)]
use core::ffi::c_void;

use crate::*;

#[cfg(use_ptmr)]
pub const TA_ALM_PTMR: UINT = 0;
#[cfg(use_ptmr)]
pub const TA_CYC_PTMR: UINT = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastLock {
    pub cnt: INT,
    pub id: ID,
    pub name: *const UB,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastMLock {
    pub flg: UINT,
    pub wai: INT,
    pub id: ID,
    pub name: *const UB,
}

#[cfg(use_ptmr)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DPTMR {
    /// Extended information
    pub exinf: *mut c_void,
    /// Physical timer attribute
    pub ptmratr: ATR,
    /// Physical timer handler address
    pub ptmrhdr: FP,
}

#[cfg(use_ptmr)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RPTMR {
    /// Physical timer clock frequency
    pub ptmrclk: UW,
    /// Maximum count
    pub maxcount: UW,
    /// Handler support
    pub defhdr: BOOL,
}
