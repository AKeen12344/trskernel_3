// The constants of include/tk/sysdepend/cpu/stm32l4/syslib.h, which tools/gen_headers.py writes from this file.

use crate::target::stm32l4::sysdef::N_INTVEC;

/// Minimum value of NVIC interrupt number
pub const MIN_NVIC_INTNO: i32 = 0;
/// Maximum value of NVIC interrupt number
pub const MAX_NVIC_INTNO: i32 = N_INTVEC - 1;
/// Minimum value of EXTI interrupt number
pub const MIN_EXTI_INTNO: i32 = 200;
/// Maximum value of EXTO interrupt number
pub const MAX_EXTI_INTNO: i32 = 239;
/// Edge trigger
pub const IM_EDGE: i32 = 0x0000;
/// Interrupt at rising edge
pub const IM_HI: i32 = 0x0002;
/// Interrupt at falling edge
pub const IM_LOW: i32 = 0x0001;
/// Interrupt at both edge
pub const IM_BOTH: i32 = 0x0003;
