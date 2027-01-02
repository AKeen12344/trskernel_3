// The constants of config/config.h, which tools/gen_headers.py writes from this file.

/// 0: Use system default address
pub const CNF_SYSTEMAREA_TOP: i32 = 0;
/// 0: Use system default address
pub const CNF_SYSTEMAREA_END: i32 = 0;
/// Task Max priority
pub const CNF_MAX_TSKPRI: i32 = 32;
/// System timer period
pub const CNF_TIMER_PERIOD: i32 = 10;
/// Task
pub const CNF_MAX_TSKID: i32 = 32;
/// Semaphore
pub const CNF_MAX_SEMID: i32 = 16;
/// Event flag
pub const CNF_MAX_FLGID: i32 = 16;
/// Mailbox
pub const CNF_MAX_MBXID: i32 = 8;
/// Mutex
pub const CNF_MAX_MTXID: i32 = 4;
/// Message buffer
pub const CNF_MAX_MBFID: i32 = 8;
/// Memory pool
pub const CNF_MAX_MPLID: i32 = 4;
/// Fixed size memory pool
pub const CNF_MAX_MPFID: i32 = 8;
/// Cyclic handler
pub const CNF_MAX_CYCID: i32 = 4;
/// Alarm handler
pub const CNF_MAX_ALMID: i32 = 8;
/// Max registered device
pub const CNF_MAX_REGDEV: i32 = 8;
/// Max open device
pub const CNF_MAX_OPNDEV: i32 = 16;
/// Max request device
pub const CNF_MAX_REQDEV: i32 = 16;
/// message buffer size for event notification
pub const CNF_DEVT_MBFSZ0: i32 = -1;
/// message max size for event notification
pub const CNF_DEVT_MBFSZ1: i32 = -1;
pub const CNF_VER_MAKER: i32 = 0;
pub const CNF_VER_PRID: i32 = 0;
pub const CNF_VER_PRVER: i32 = 3;
pub const CNF_VER_PRNO1: i32 = 0;
pub const CNF_VER_PRNO2: i32 = 0;
pub const CNF_VER_PRNO3: i32 = 0;
pub const CNF_VER_PRNO4: i32 = 0;
/// 1: Valid  0: Invalid
pub const USE_LEGACY_API: i32 = 0;
/// Maximum number of Rendezvous
pub const CNF_MAX_PORID: i32 = 0;
/// Exception stack size
pub const CNF_EXC_STACK_SIZE: i32 = 2048;
/// Temporary stack size
pub const CNF_TMP_STACK_SIZE: i32 = 1024;
/// Use zero-clear bss section
pub const USE_NOINIT: i32 = 0;
/// Use dynamic memory allocation
pub const USE_IMALLOC: i32 = 1;
/// Use System shutdown
pub const USE_SHUTDOWN: i32 = 1;
/// Use power management (tk_set_pow)
pub const USE_LOWPOWER: i32 = 0;
/// Use static interrupt vector table
pub const USE_STATIC_IVT: i32 = 0;
/// Check unsupported function (E_NOSPT)
pub const CHK_NOSPT: i32 = 1;
/// Check reservation attribute error (E_RSATR)
pub const CHK_RSATR: i32 = 1;
/// Check parameter (E_PAR)
pub const CHK_PAR: i32 = 1;
/// Check object ID range (E_ID)
pub const CHK_ID: i32 = 1;
/// Check Object Access Violation (E_OACV)
pub const CHK_OACV: i32 = 1;
/// Check whether task-independent part is running (E_CTX)
pub const CHK_CTX: i32 = 1;
/// Check dispatch disable part
pub const CHK_CTX1: i32 = 1;
/// Check task independent part
pub const CHK_CTX2: i32 = 1;
/// Check if its own task is specified (E_OBJ)
pub const CHK_SELF: i32 = 1;
/// Check const-type parameter
pub const CHK_TKERNEL_CONST: i32 = 1;
/// 1: Use UserInit  0: Do not use UserInit
pub const USE_USERINIT: i32 = 0;
/// UserInit start address
pub const RI_USERINIT: i32 = 0;
/// 1:Valid   0:invalid
pub const USE_STATIC_SYS_MEM: i32 = 0;
/// Memory size to statically allocate.
pub const SYSTEM_MEM_SIZE: i32 = 15*1024;
/// 1:Valid   0:invalid
pub const USE_DEBUG_SYSMEMINFO: i32 = 1;
/// Use mT-Kernel/DS
pub const USE_DBGSPT: i32 = 1;
/// Use DS object name
pub const USE_OBJECT_NAME: i32 = 0;
/// DS Object name length
pub const OBJECT_NAME_LENGTH: i32 = 8;
/// T-Monitor API
pub const USE_TMONITOR: i32 = 1;
/// System Message
pub const USE_SYSTEM_MESSAGE: i32 = 1;
/// Excepttion debug message
pub const USE_EXCEPTION_DBG_MSG: i32 = 1;
/// Tsak debug message
pub const USE_TASK_DBG_MSG: i32 = 0;
/// Use Cache
pub const USE_CACHE: i32 = 1;
/// The ESP32-C6 has no FPU
#[cfg(target_arch = "riscv32")]
pub const USE_FPU: i32 = 0;
/// Use FPU
#[cfg(not(target_arch = "riscv32"))]
pub const USE_FPU: i32 = 1;
/// Use DSP
pub const USE_DSP: i32 = 0;
/// No effect on the targets here
pub const ALWAYS_FPU_ATR: i32 = 1;
/// Use Physical timer
pub const USE_PTMR: i32 = 0;
/// Use Sample device driver
pub const USE_SDEV_DRV: i32 = 0;
/// Use <stddef.h>
pub const USE_STDINC_STDDEF: i32 = 1;
/// Use <stdint.h>
pub const USE_STDINC_STDINT: i32 = 1;
pub const DONT_USE_RESETHDR: i32 = 1;
pub const ADD_PREFIX_MAIN_FUNC: i32 = 1;
/// 1:Valid   0:invalid
pub const USE_SPMON: i32 = 1;
