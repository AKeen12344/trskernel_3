// The constants of include/sys/sysdepend/cpu/core/armv7m/profile.h, which tools/gen_headers.py writes from this file.

use crate::target::armv7m::machine::ALLOW_MISALIGN;
use crate::target::armv7m::machine::BIGENDIAN;

/// Memory misalign access is permitted
pub const TK_ALLOW_MISALIGN: i32 = ALLOW_MISALIGN;
/// Is Big Endian (Must be defined)
pub const TK_BIGENDIAN: i32 = BIGENDIAN;
/// Support of FPU
#[cfg(target_arch = "arm")]
pub const TK_SUPPORT_FPU: bool = true;
/// Support of co-processor-0
#[cfg(target_arch = "arm")]
pub const TK_SUPPORT_COP0: bool = true;
/// Support of FPU
#[cfg(not(target_arch = "arm"))]
pub const TK_SUPPORT_FPU: bool = false;
/// Support of co-processor-0
#[cfg(not(target_arch = "arm"))]
pub const TK_SUPPORT_COP0: bool = false;
/// Support of co-processor-1
pub const TK_SUPPORT_COP1: bool = false;
/// Support of co-processor-2
pub const TK_SUPPORT_COP2: bool = false;
/// Support of co-processor-3
pub const TK_SUPPORT_COP3: bool = false;
/// Support of get/set register operation
pub const TK_SUPPORT_REGOPS: bool = true;
/// Support of assembly language function entry/exit
pub const TK_SUPPORT_ASM: bool = false;
/// Support of interrupt controller management.
pub const TK_SUPPORT_INTCTRL: bool = true;
/// Can specify interrupt priority level
pub const TK_HAS_ENAINTLEVEL: bool = true;
/// Support of get/set of CPU interrupt mask level
pub const TK_SUPPORT_CPUINTLEVEL: bool = true;
/// Support of get/set of interrupt controller interrupt mask level
pub const TK_SUPPORT_CTRLINTLEVEL: bool = false;
/// Supoprt of interrupt mode setting
pub const TK_SUPPORT_INTMODE: bool = true;
/// support of cache control
pub const TK_SUPPORT_CACHECTRL: bool = false;
/// Support of set cache mode
pub const TK_SUPPORT_SETCACHEMODE: bool = false;
/// Support of write-back cache
pub const TK_SUPPORT_WBCACHE: bool = false;
/// Support of write-through cache
pub const TK_SUPPORT_WTCACHE: bool = false;
pub const TK_MEM_RNG0: i32 = 0;
pub const TK_MEM_RNG1: i32 = 0;
pub const TK_MEM_RNG2: i32 = 0;
pub const TK_MEM_RNG3: i32 = 0;
/// Support of micro wait
pub const TK_SUPPORT_MICROWAIT: bool = true;
