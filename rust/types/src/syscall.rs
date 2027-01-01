//! System call constants and packets.
//!
//! Mirrors `include/tk/syscall.h`. `tests/abi/abi.py` checks every item here against C.

use core::ffi::c_void;

use crate::*;

/// Its own task specify
pub const TSK_SELF: ID = 0;
/// Specify priority at task startup
pub const TPRI_INI: PRI = 0;
/// Specify highest priority during running
pub const TPRI_RUN: PRI = 0;
/// Program by assembler
pub const TA_ASM: ATR = 0x00000000;
/// Program by high level programming language
pub const TA_HLNG: ATR = 0x00000001;
/// Specify user buffer
pub const TA_USERBUF: ATR = 0x00000020;
/// Use object name
pub const TA_DSNAME: ATR = 0x00000040;
/// Extended attributes
pub const TA_EXTEND: ATR = 0xFFFF0000;
/// Protection level 0
pub const TA_RNG0: ATR = 0x00000000;
/// Protection level 1
pub const TA_RNG1: ATR = 0x00000100;
/// Protection level 2
pub const TA_RNG2: ATR = 0x00000200;
/// Protection level 3
pub const TA_RNG3: ATR = 0x00000300;
/// Use coprocessor (ID=0)
pub const TA_COP0: ATR = 0x00001000;
/// Use coprocessor (ID=1)
pub const TA_COP1: ATR = 0x00002000;
/// Use coprocessor (ID=2)
pub const TA_COP2: ATR = 0x00004000;
/// Use coprocessor (ID=3)
pub const TA_COP3: ATR = 0x00008000;
/// RUN
pub const TTS_RUN: UINT = 0x00000001;
/// READY
pub const TTS_RDY: UINT = 0x00000002;
/// WAIT
pub const TTS_WAI: UINT = 0x00000004;
/// SUSPEND
pub const TTS_SUS: UINT = 0x00000008;
/// WAIT-SUSPEND
pub const TTS_WAS: UINT = 0x0000000c;
/// DORMANT
pub const TTS_DMT: UINT = 0x00000010;
/// Wait disable rejection state
pub const TTS_NODISWAI: UINT = 0x00000080;
/// Wait caused by wakeup wait
pub const TTW_SLP: UW = 0x00000001;
/// Wait caused by task delay
pub const TTW_DLY: UW = 0x00000002;
/// Semaphore wait
pub const TTW_SEM: UW = 0x00000004;
/// Event flag wait
pub const TTW_FLG: UW = 0x00000008;
/// Mail box wait
pub const TTW_MBX: UW = 0x00000040;
/// Mutex wait
pub const TTW_MTX: UW = 0x00000080;
/// Message buffer send wait
pub const TTW_SMBF: UW = 0x00000100;
/// Message buffer receive wait
pub const TTW_RMBF: UW = 0x00000200;
/// Rendezvous call wait
pub const TTW_CAL: UW = 0x00000400;
/// Rendezvous accept wait
pub const TTW_ACP: UW = 0x00000800;
/// Rendezvous end wait
pub const TTW_RDV: UW = 0x00001000;
/// Fixed size memory pool wait
pub const TTW_MPF: UW = 0x00002000;
/// Variable size memory pool wait
pub const TTW_MPL: UW = 0x00004000;
/// Manage wait task by FIFO
pub const TA_TFIFO: ATR = 0x00000000;
/// Manage wait task by priority order
pub const TA_TPRI: ATR = 0x00000001;
/// Give priority to task at head of wait queue
pub const TA_FIRST: ATR = 0x00000000;
/// Give priority to task whose request counts is less
pub const TA_CNT: ATR = 0x00000002;
/// Priority inherited protocol
pub const TA_INHERIT: ATR = 0x00000002;
/// Upper limit priority protocol
pub const TA_CEILING: ATR = 0x00000003;
/// Disable multiple tasks wait
pub const TA_WSGL: ATR = 0x00000000;
/// Enable multiple tasks wait
pub const TA_WMUL: ATR = 0x00000008;
/// AND wait
pub const TWF_ANDW: UINT = 0x00000000;
/// OR wait
pub const TWF_ORW: UINT = 0x00000001;
/// All clear specify
pub const TWF_CLR: UINT = 0x00000010;
/// Only condition bit clear specify
pub const TWF_BITCLR: UINT = 0x00000020;
/// Manage messages by FIFO
pub const TA_MFIFO: ATR = 0x00000000;
/// Manage messages by priority order
pub const TA_MPRI: ATR = 0x00000002;
/// Cycle handler startup
pub const TA_STA: ATR = 0x00000002;
/// Save cycle handler phase
pub const TA_PHS: ATR = 0x00000004;
/// Cycle handler is not operating
pub const TCYC_STP: UINT = 0x00;
/// Cycle handler is operating
pub const TCYC_STA: UINT = 0x01;
/// Alarm handler is not operating
pub const TALM_STP: UINT = 0x00;
/// Alarm handler is operating
pub const TALM_STA: UINT = 0x01;
/// During execution of task part(context)
pub const TSS_TSK: UINT = 0x00;
/// During dispatch disable
pub const TSS_DDSP: UINT = 0x01;
/// During Interrupt disable
pub const TSS_DINT: UINT = 0x02;
/// During execution of task independent part
pub const TSS_INDP: UINT = 0x04;
/// During execution of semi-task part
pub const TSS_QTSK: UINT = 0x08;
/// Transit to suspend state
pub const TPW_DOSUSPEND: UINT = 1;
/// Power-saving mode switch disable
pub const TPW_DISLOWPOW: UINT = 2;
/// Power-saving mode switch enable
pub const TPW_ENALOWPOW: UINT = 3;
/// Device name length
pub const L_DEVNM: usize = 8;
// Device attribute (ATR): IIII IIII IIII IIII PRxx xxxx KKKK KKKK. The first
// 16 bits depend on the device and are defined by each one; the last 16 are the
// standard attributes below.
/// P: Write protected
pub const TD_PROTECT: UINT = 0x8000;
/// R: Media remove enabled
pub const TD_REMOVABLE: UINT = 0x4000;
/// K: Device/media type
pub const TD_DEVKIND: UINT = 0x00ff;
/// Device type
pub const TD_DEVTYPE: UINT = 0x00f0;
/// Undefined/Unknown
pub const TDK_UNDEF: ATR = 0x0000;
/// Disk device
pub const TDK_DISK: ATR = 0x0010;
/// Other disks
pub const TDK_DISK_UNDEF: ATR = 0x0010;
/// RAM disk (Use main memory)
pub const TDK_DISK_RAM: ATR = 0x0011;
/// ROM disk (Use main memory)
pub const TDK_DISK_ROM: ATR = 0x0012;
/// Flash ROM, other silicon disks
pub const TDK_DISK_FLA: ATR = 0x0013;
/// Floppy disk
pub const TDK_DISK_FD: ATR = 0x0014;
/// Hard disk
pub const TDK_DISK_HD: ATR = 0x0015;
/// CD-ROM
pub const TDK_DISK_CDROM: ATR = 0x0016;
/// Read only
pub const TD_READ: UINT = 0x0001;
/// Write only
pub const TD_WRITE: UINT = 0x0002;
/// Read and write
pub const TD_UPDATE: UINT = 0x0003;
/// Exclusive
pub const TD_EXCL: UINT = 0x0100;
/// Exclusive write
pub const TD_WEXCL: UINT = 0x0200;
/// Exclusive read
pub const TD_REXCL: UINT = 0x0400;
/// Media eject
pub const TD_EJECT: UINT = 0x0001;
/// Suspend
pub const TD_SUSPEND: UINT = 0x0001;
/// Disable suspend
pub const TD_DISSUS: UINT = 0x0002;
/// Enable suspend
pub const TD_ENASUS: UINT = 0x0003;
/// Get suspend disable request count
pub const TD_CHECK: UINT = 0x0004;
/// Specify forced suspend
pub const TD_FORCE: UINT = 0x8000;
/// RW:Message buffer ID for event notification
pub const TDN_EVENT: W = -1;
/// R-:Disk information
pub const TDN_DISKINFO: W = -2;
/// R-:Display device specification
pub const TDN_DISPSPEC: W = -3;
/// R-:PC card information
pub const TDN_PCMCIAINFO: W = -4;
/// Every time open/close
pub const TDA_OPENREQ: ATR = 0x0001;
/// Read request
pub const TDC_READ: INT = 1;
/// Write request
pub const TDC_WRITE: INT = 2;
/// Suspend
pub const TDV_SUSPEND: INT = -1;
/// Resume
pub const TDV_RESUME: INT = -2;
/// PC card event (Refer card manager)
pub const TDV_CARDEVT: INT = 1;
/// USB event     (Refer USB manager)
pub const TDV_USBEVT: INT = 2;
/// Undefined
pub const TDE_unknown: TDEvtTyp = 0;
/// Media insert
pub const TDE_MOUNT: TDEvtTyp = 0x01;
/// Media eject
pub const TDE_EJECT: TDEvtTyp = 0x02;
/// Media incorrect insert
pub const TDE_ILLMOUNT: TDEvtTyp = 0x03;
/// Media incorrect eject
pub const TDE_ILLEJECT: TDEvtTyp = 0x04;
/// Media re-insert
pub const TDE_REMOUNT: TDEvtTyp = 0x05;
/// Card battery low
pub const TDE_CARDBATLOW: TDEvtTyp = 0x06;
/// Card battery abnormal
pub const TDE_CARDBATFAIL: TDEvtTyp = 0x07;
/// Media eject request
pub const TDE_REQEJECT: TDEvtTyp = 0x08;
/// PD button state change
pub const TDE_PDBUT: TDEvtTyp = 0x11;
/// PD position move
pub const TDE_PDMOVE: TDEvtTyp = 0x12;
/// PD state change
pub const TDE_PDSTATE: TDEvtTyp = 0x13;
/// PD extended event
pub const TDE_PDEXT: TDEvtTyp = 0x14;
/// Key down
pub const TDE_KEYDOWN: TDEvtTyp = 0x21;
/// Key up
pub const TDE_KEYUP: TDEvtTyp = 0x22;
/// Meta key state change
pub const TDE_KEYMETA: TDEvtTyp = 0x23;
/// Power switch off
pub const TDE_POWEROFF: TDEvtTyp = 0x31;
/// Power low
pub const TDE_POWERLOW: TDEvtTyp = 0x32;
/// Power abnormal
pub const TDE_POWERFAIL: TDEvtTyp = 0x33;
/// Automatic suspend
pub const TDE_POWERSUS: TDEvtTyp = 0x34;
/// Clock update
pub const TDE_POWERUPTM: TDEvtTyp = 0x35;
/// Automatic power on notification
pub const TDE_CKPWON: TDEvtTyp = 0x41;

/// Task creation information tk_cre_tsk
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CTSK {
    /// Extended information
    pub exinf: *mut c_void,
    /// Task attribute
    pub tskatr: ATR,
    /// Task startup address
    pub task: FP,
    /// Priority at task startup
    pub itskpri: PRI,
    /// User stack size (byte)
    pub stksz: SZ,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
    /// User buffer
    pub bufptr: *mut c_void,
}

/// Task state information tk_ref_tsk
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RTSK {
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
}

/// Semaphore creation information tk_cre_sem
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CSEM {
    /// Extended information
    pub exinf: *mut c_void,
    /// Semaphore attribute
    pub sematr: ATR,
    /// Semaphore initial count value
    pub isemcnt: INT,
    /// Semaphore maximum count value
    pub maxsem: INT,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

/// Semaphore state information tk_ref_sem
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RSEM {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Current semaphore value
    pub semcnt: INT,
}

/// Mutex creation information tk_cre_mtx
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMTX {
    /// Extended information
    pub exinf: *mut c_void,
    /// Mutex attribute
    pub mtxatr: ATR,
    /// Upper limit priority of mutex
    pub ceilpri: PRI,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

/// Mutex state information tk_ref_mtx
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMTX {
    /// Extended information
    pub exinf: *mut c_void,
    /// Locking task ID
    pub htsk: ID,
    /// Lock wait task ID
    pub wtsk: ID,
}

/// Event flag creation information tk_cre_flg
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CFLG {
    /// Extended information
    pub exinf: *mut c_void,
    /// Event flag attribute
    pub flgatr: ATR,
    /// Event flag initial value
    pub iflgptn: UINT,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

/// Event flag state information tk_ref_flg
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RFLG {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Current event flag pattern
    pub flgptn: UINT,
}

/// Mail box creation information tk_cre_mbx
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMBX {
    /// Extended information
    pub exinf: *mut c_void,
    /// Mail box attribute
    pub mbxatr: ATR,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

/// Mail box message header
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_MSG {
    /// Area for message queue
    pub msgque: [*mut c_void; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_MSG_PRI {
    /// Area for message queue
    pub msgque: T_MSG,
    /// Message priority
    pub msgpri: PRI,
}

/// Mail box state information tk_ref_mbx
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMBX {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Next received message
    pub pk_msg: *mut T_MSG,
}

/// Message buffer creation information tk_cre_mbf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMBF {
    /// Extended information
    pub exinf: *mut c_void,
    /// Message buffer attribute
    pub mbfatr: ATR,
    /// Message buffer size (byte)
    pub bufsz: SZ,
    /// Maximum length of message (byte)
    pub maxmsz: INT,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
    /// User buffer
    pub bufptr: *mut c_void,
}

/// Message buffer state information tk_ref_mbf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMBF {
    /// Extended information
    pub exinf: *mut c_void,
    /// Receive wait task ID
    pub wtsk: ID,
    /// Send wait task ID
    pub stsk: ID,
    /// Next received message size (byte)
    pub msgsz: INT,
    /// Free buffer size (byte)
    pub frbufsz: SZ,
    /// Maximum length of message (byte)
    pub maxmsz: INT,
}

/// Rendezvous port creation information tk_cre_por
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CPOR {
    /// Extended information
    pub exinf: *mut c_void,
    /// Port attribute
    pub poratr: ATR,
    /// Maximum length of call message (byte)
    pub maxcmsz: INT,
    /// Maximum length of replay message (byte)
    pub maxrmsz: INT,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

/// Rendezvous port state information tk_ref_por
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RPOR {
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

/// Interrupt handler definition information tk_def_int
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DINT {
    /// Interrupt handler attribute
    pub intatr: ATR,
    /// Interrupt handler address
    pub inthdr: FP,
}

/// Variable size memory pool creation information tk_cre_mpl
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMPL {
    /// Extended information
    pub exinf: *mut c_void,
    /// Memory pool attribute
    pub mplatr: ATR,
    /// Size of whole memory pool (byte)
    pub mplsz: SZ,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
    /// User buffer
    pub bufptr: *mut c_void,
}

/// Variable size memory pool state information tk_ref_mpl
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMPL {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Total size of free area (byte)
    pub frsz: SZ,
    /// Size of maximum continuous free area (byte)
    pub maxsz: SZ,
}

/// Fixed size memory pool state information tk_cre_mpf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMPF {
    /// Extended information
    pub exinf: *mut c_void,
    /// Memory pool attribute
    pub mpfatr: ATR,
    /// Number of blocks in whole memory pool
    pub mpfcnt: SZ,
    /// Fixed size memory block size (byte)
    pub blfsz: SZ,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
    /// User buffer
    pub bufptr: *mut c_void,
}

/// Fixed size memory pool state information tk_ref_mpf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMPF {
    /// Extended information
    pub exinf: *mut c_void,
    /// Wait task ID
    pub wtsk: ID,
    /// Number of free area blocks
    pub frbcnt: SZ,
}

/// Cycle handler creation information tk_cre_cyc
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CCYC {
    /// Extended information
    pub exinf: *mut c_void,
    /// Cycle handler attribute
    pub cycatr: ATR,
    /// Cycle handler address
    pub cychdr: FP,
    /// Cycle interval
    pub cyctim: RELTIM,
    /// Cycle phase
    pub cycphs: RELTIM,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

/// Cycle handler state information tk_ref_cyc
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RCYC {
    /// Extended information
    pub exinf: *mut c_void,
    /// Remaining time until next handler startup
    pub lfttim: RELTIM,
    /// Cycle handler status
    pub cycstat: UINT,
}

/// Alarm handler creation information tk_cre_alm
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CALM {
    /// Extended information
    pub exinf: *mut c_void,
    /// Alarm handler attribute
    pub almatr: ATR,
    /// Alarm handler address
    pub almhdr: FP,
    /// Object name
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

/// Alarm handler state information tk_ref_alm
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RALM {
    /// Extended information
    pub exinf: *mut c_void,
    /// Remaining time until handler startup
    pub lfttim: RELTIM,
    /// Alarm handler state
    pub almstat: UINT,
}

/// Version information tk_ref_ver
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RVER {
    /// OS manufacturer
    pub maker: UH,
    /// OS identification number
    pub prid: UH,
    /// Specification version
    pub spver: UH,
    /// OS product version
    pub prver: UH,
    /// Product number, Product management information
    pub prno: [UH; 4],
}

/// System state information tk_ref_sys
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RSYS {
    /// System state
    pub sysstat: UINT,
    /// ID of task in execution state
    pub runtskid: ID,
    /// ID of the task that should be the execution state
    pub schedtskid: ID,
}

/// Subsystem definition information tk_def_ssy
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DSSY {
    /// Subsystem attribute
    pub ssyatr: ATR,
    /// Subsystem priority
    pub ssypri: PRI,
    /// Extended SVC handler address
    pub svchdr: FP,
    /// Break function address
    pub breakfn: FP,
    /// Event function address
    pub eventfn: FP,
}

/// Subsystem state information tk_ref_ssy
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RSSY {
    /// Subsystem priority
    pub ssypri: PRI,
}

/// Device information
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RDEV {
    /// Device attribute
    pub devatr: ATR,
    /// Specific data block size (-1: Unknown)
    pub blksz: W,
    /// Number of subunits
    pub nsub: INT,
    /// 0: Physical device, 1 - nsub: Subunit number +1
    pub subno: INT,
}

/// Registration device information
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_LDEV {
    /// Device attribute
    pub devatr: ATR,
    /// Specific data block size (-1: Unknown)
    pub blksz: W,
    /// Number of subunits
    pub nsub: INT,
    /// Physical device name
    pub devnm: [UB; L_DEVNM],
}

/// Device event message format
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DEVEVT {
    /// Event type
    pub evttyp: TDEvtTyp,
}

/// Device event message format with device ID
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DEVEVT_ID {
    /// Event type
    pub evttyp: TDEvtTyp,
    /// Device ID
    pub devid: ID,
}

/// Device registration information
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DDEV {
    /// Extended information
    pub exinf: *mut c_void,
    /// Driver attribute
    pub drvatr: ATR,
    /// Device attribute
    pub devatr: ATR,
    /// Number of subunits
    pub nsub: INT,
    /// Specific data block size (-1: Unknown)
    pub blksz: W,
    /// Open function
    pub openfn: FP,
    /// Close function
    pub closefn: FP,
    /// Execute function
    pub execfn: FP,
    /// Completion wait function
    pub waitfn: FP,
    /// Abort function
    pub abortfn: FP,
    /// Event function
    pub eventfn: FP,
}

/// Device initial setting information
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_IDEV {
    /// Message buffer ID for event notification
    pub evtmbfid: ID,
}

/// Device request packet I: Input parameter O: Output parameter
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DEVREQ {
    /// I:Link to request packet (NULL:End)
    pub next: *mut T_DEVREQ,
    /// X:Extended information
    pub exinf: *mut c_void,
    /// I:Target device ID
    pub devid: ID,
    /// C bit fields `cmd:4` (signed) and `abort:1`
    pub cmd_abort: UINT,
    /// I:Start data number
    pub start: W,
    /// I:Request size
    pub size: W,
    /// I:Input/output buffer address
    pub buf: *mut c_void,
    /// O:Result size
    pub asize: W,
    /// O:Result error
    pub error: ER,
}

impl T_DEVREQ {
    /// The request command, `TDC_*` or a driver's own.
    pub fn cmd(&self) -> INT {
        ((self.cmd_abort << 28) as INT) >> 28
    }
    pub fn set_cmd(&mut self, cmd: INT) {
        self.cmd_abort = self.cmd_abort & !0xf | (cmd as UINT & 0xf);
    }
    /// True while an abort request is running.
    pub fn abort(&self) -> bool {
        self.cmd_abort & 0x10 != 0
    }
    pub fn set_abort(&mut self, abort: bool) {
        self.cmd_abort = self.cmd_abort & !0x10 | ((abort as UINT) << 4);
    }
}
