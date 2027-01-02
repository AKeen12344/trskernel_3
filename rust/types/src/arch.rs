//! Register packets, which differ between processors.
//!
//! Mirrors `include/tk/sysdepend/cpu/core/*/cpudef.h`.

use core::ffi::c_void;

use crate::*;

/// General purpose registers, for `tk_get_reg` and `tk_set_reg`
#[cfg(target_arch = "arm")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_REGS {
    /// General purpose registers R0-R12
    pub r: [VW; 13],
    /// Link register R14
    pub lr: *mut c_void,
}

/// Exception-related registers, for `tk_get_reg` and `tk_set_reg`
#[cfg(target_arch = "arm")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_EIT {
    /// Program counter R15
    pub pc: *mut c_void,
    /// Program status register
    pub xpsr: UW,
    /// Task mode flag
    pub taskmode: UW,
}

/// Co-processor register
#[cfg(all(target_arch = "arm", use_fpu))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_COPREGS {
    /// FPU registers S0-S31
    pub s: [VW; 32],
    /// Floating-point Status and Control Register
    pub fpscr: UW,
}

/// General purpose registers, for `tk_get_reg` and `tk_set_reg`
#[cfg(target_arch = "riscv32")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_REGS {
    /// a0-a7, s0-s11, t0-t6
    pub r: [VW; 27],
    /// Return address x1
    pub ra: *mut c_void,
}

/// Exception-related registers, for `tk_get_reg` and `tk_set_reg`
#[cfg(target_arch = "riscv32")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_EIT {
    /// mepc
    pub pc: *mut c_void,
    pub mstatus: UW,
    /// Task mode flag
    pub taskmode: UW,
}

/// Control registers, for `tk_get_reg` and `tk_set_reg`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CREGS {
    /// System stack pointer
    pub ssp: *mut c_void,
}

/// Coprocessor attributes a task may have on this processor.
#[cfg(all(target_arch = "arm", use_fpu))]
pub const TA_COPS: ATR = 0x0000_1000;
#[cfg(not(all(target_arch = "arm", use_fpu)))]
pub const TA_COPS: ATR = 0;

/// Without an FPU the value is only used to check API calls.
pub const TA_FPU: ATR = 0x0000_1000;
