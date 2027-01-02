// The constants of include/sys/profile.h, which tools/gen_headers.py writes from this file.

use crate::config::CNF_MAX_TSKPRI;
use crate::config::USE_DBGSPT;
use crate::config::USE_IMALLOC;
use crate::config::USE_OBJECT_NAME;

/// micro T-Kernel magic number
pub const TK_SPECVER_MAGIC: i32 = 6;
/// major version number
pub const TK_SPECVER_MAJOR: i32 = 3;
/// minor version number
pub const TK_SPECVER_MINOR: i32 = 0;
pub const TK_SPECVER: i32 = (TK_SPECVER_MAJOR << 8) | TK_SPECVER_MINOR;
/// Maximum task priority
pub const TK_MAX_TSKPRI: i32 = CNF_MAX_TSKPRI;
/// Maximum queuing number of the task wakeup requests.
pub const TK_WAKEUP_MAXCNT: i32 = 2147483647;
/// Maximum semaphore count
pub const TK_SEMAPHORE_MAXCNT: i32 = 2147483647;
pub const TK_SUSPEND_MAXCNT: i32 = 2147483647;
/// Support of task event
pub const TK_SUPPORT_TASKEVENT: bool = false;
/// Support of disabling wait (API: tk_dis_wai)
pub const TK_SUPPORT_DISWAI: bool = false;
/// Support of user-specified buffer (TA_USERBUF)
pub const TK_SUPPORT_USERBUF: bool = true;
/// Support of automatic buffer allocation (No TA_USERBUF specification)
pub const TK_SUPPORT_AUTOBUF: bool = true;
/// Support of memory allocation library
pub const TK_SUPPORT_MEMLIB: i32 = USE_IMALLOC;
/// Support of task exception
pub const TK_SUPPORT_TASKEXCEPTION: bool = false;
/// Support of subsystem
pub const TK_SUPPORT_SUBSYSTEM: bool = false;
/// Support of subsystem event processing
pub const TK_SUPPORT_SSYEVENT: bool = false;
/// Support of getting system configuration information
pub const TK_SUPPORT_SYSCONF: bool = false;
/// Support of 64-bit data types (D, UD, VD)
pub const TK_HAS_DOUBLEWORD: bool = true;
/// Support of microsecond
pub const TK_SUPPORT_USEC: bool = false;
/// Support of Large Mass-storage Device (64-bit)
pub const TK_SUPPORT_LARGEDEV: bool = false;
/// Support of sub error code
pub const TK_SUPPORT_SERCD: bool = false;
/// Use CPU Trap instruction for system call entry
pub const TK_TRAP_SVC: bool = false;
/// Task has a separate system stack.
pub const TK_HAS_SYSSTACK: bool = false;
/// Support of UTC(Unix style)
pub const TK_SUPPORT_UTC: bool = true;
/// Support of TRON time
pub const TK_SUPPORT_TRONTIME: bool = true;
/// Support of DS object names
pub const TK_SUPPORT_DSNAME: i32 = USE_OBJECT_NAME;
/// Support of T-Kernel/DS
pub const TK_SUPPORT_DBGSPT: i32 = USE_DBGSPT;
