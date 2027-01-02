//! Debugger support.
//!
//! Mirrors `include/tk/dbgspt.h`. `tests/abi/abi.py` checks every item here against C.

use core::ffi::c_void;

use crate::*;

pub const TN_TSK: INT = 0x01;
pub const TN_SEM: INT = 0x02;
pub const TN_FLG: INT = 0x03;
pub const TN_MBX: INT = 0x04;
pub const TN_MBF: INT = 0x05;
pub const TN_POR: INT = 0x06;
pub const TN_MTX: INT = 0x07;
pub const TN_MPL: INT = 0x08;
pub const TN_MPF: INT = 0x09;
pub const TN_CYC: INT = 0x0a;
pub const TN_ALM: INT = 0x0b;

/// Semaphore state information td_ref_sem
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RSEM {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Current semaphore value
    pub semcnt: INT,
}

/// Event flag state information td_ref_flg
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RFLG {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Current event flag pattern
    pub flgptn: UINT,
}

/// Mail box state information td_ref_mbx
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMBX {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Next received message
    pub pk_msg: *mut T_MSG,
}

/// Mutex state information td_ref_mtx
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMTX {
    /// Extended information
    pub exinf: *mut c_void,
    /// Locking task ID
    pub htsk: ID,
    /// Lock wait task ID
    pub wtsk: ID,
}

/// Message buffer state information td_ref_mbf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMBF {
    /// Extended information
    pub exinf: *mut c_void,
    /// Receive wait task ID
    pub wtsk: ID,
    /// Send wait task ID
    pub stsk: ID,
    /// Next received message size (byte)
    pub msgsz: INT,
    /// Free buffer size (byte)
    pub frbufsz: W,
    /// Maximum length of message (byte)
    pub maxmsz: INT,
}

/// Rendezvous port state information td_ref_por
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RPOR {
    /// Extended information
    pub exinf: *mut c_void,
    /// Call wait task ID
    pub wtsk: ID,
    /// Receive wait task ID
    pub atsk: ID,
    /// Maximum length of call message (byte)
    pub maxcmsz: INT,
    /// Maximum length of replay message (byte)
    pub maxrmsz: INT,
}

/// Fixed size memory pool state information td_ref_mpf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMPF {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Number of free blocks
    pub frbcnt: W,
}

/// Variable size memory pool state information td_ref_mpl
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMPL {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Total size of free area (byte)
    pub frsz: W,
    /// Size of maximum continuous free area (byte)
    pub maxsz: W,
}

/// Cycle handler state information td_ref_cyc
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RCYC {
    /// Extended information
    pub exinf: *mut c_void,
    /// Remaining time until next handler startup
    pub lfttim: RELTIM,
    /// Cycle handler status
    pub cycstat: UINT,
}

/// Alarm handler state information td_ref_alm
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RALM {
    /// Extended information
    pub exinf: *mut c_void,
    /// Remaining time until handler startup
    pub lfttim: RELTIM,
    /// Alarm handler status
    pub almstat: UINT,
}

/// Subsystem state information td_ref_ssy
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RSSY {
    /// Subsystem priority
    pub ssypri: PRI,
    /// Resource management block size (byte)
    pub resblksz: W,
}

/// Task state information td_ref_tsk
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RTSK {
    /// Extended information
    pub exinf: *mut c_void,
    /// Current priority
    pub tskpri: PRI,
    /// Base priority
    pub tskbpri: PRI,
    /// Task state
    pub tskstat: UINT,
    /// Wait factor
    pub tskwait: UW,
    /// Wait object ID
    pub wid: ID,
    /// Number of wakeup requests queuing
    pub wupcnt: INT,
    /// Number of SUSPEND request nests
    pub suscnt: INT,
    /// Task startup address
    pub task: FP,
    /// stack size (byte)
    pub stksz: W,
    /// stack pointer initial value
    pub istack: *mut c_void,
}

/// Task statistics information td_inf_tsk
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_ITSK {
    /// Cumulative system execution time (milliseconds)
    pub stime: RELTIM,
    /// Cumulative user execution time (milliseconds)
    pub utime: RELTIM,
}

/// System state information td_ref_sys
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RSYS {
    /// System state
    pub sysstat: UINT,
    /// ID of task in execution state
    pub runtskid: ID,
    /// ID of task that should be in execution state
    pub schedtskid: ID,
}

/// System call/extended SVC trace definition td_hok_svc
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_HSVC {
    /// Hook routine before calling
    pub enter: FP,
    /// Hook routine after calling
    pub leave: FP,
}

/// Task dispatch trace definition td_hok_dsp
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_HDSP {
    /// Hook routine when starting execution
    pub exec: FP,
    /// Hook routine when stopping execution
    pub stop: FP,
}

/// Exception/Interrupt trace definition td_hok_int
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_HINT {
    /// Hook routine before calling handler
    pub enter: FP,
    /// Hook routine after calling handler
    pub leave: FP,
}
