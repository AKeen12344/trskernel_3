// The constants of include/sys/sysdepend/cpu/core/armv7m/sysdef.h, which tools/gen_headers.py writes from this file.

/// Condition flag Negative
pub const PSR_N: u32 = 0x80000000;
/// Zero
pub const PSR_Z: i32 = 0x40000000;
/// Carry
pub const PSR_C: i32 = 0x20000000;
/// Overflow
pub const PSR_V: i32 = 0x10000000;
/// Saturation
pub const PSR_Q: i32 = 0x08000000;
/// Interrupt status mask
pub const PSR_INT_MSK: i32 = 0x000000FF;
/// User mode, No Exception
pub const EXP_USR: i32 = 0;
/// Reset
pub const EXP_RST: i32 = 1;
/// Non Maskable Interrupt
pub const EXP_NMI: i32 = 2;
/// Hardware fault
pub const EXP_HDF: i32 = 3;
/// Memory fault
pub const EXP_MEM: i32 = 4;
/// Bus fault
pub const EXP_BUS: i32 = 5;
/// Usage fault
pub const EXP_USF: i32 = 6;
/// SVC call
pub const EXP_SVC: i32 = 11;
/// Debug monitor
pub const EXP_DBG: i32 = 12;
/// Software asynchronous System call
pub const EXP_PSV: i32 = 14;
/// System tick
pub const EXP_STK: i32 = 15;
pub const SCB_ICSR: u32 = 0xE000ED04;
pub const SCB_VTOR: u32 = 0xE000ED08;
pub const SCB_AIRCR: u32 = 0xE000ED0C;
pub const SCB_SCR: u32 = 0xE000ED10;
pub const SCB_CCR: u32 = 0xE000ED14;
pub const SCB_SHPR1: u32 = 0xE000ED18;
pub const SCB_SHPR2: u32 = 0xE000ED1C;
pub const SCB_SHPR3: u32 = 0xE000ED20;
pub const SCB_SHCSR: u32 = 0xE000ED24;
pub const SCB_CFSR: u32 = 0xE000ED28;
pub const SCB_HFSR: u32 = 0xE000ED2C;
pub const SCB_MMFAR: u32 = 0xE000ED34;
pub const SCB_BFAR: u32 = 0xE000ED38;
pub const SCB_STIR: u32 = 0xE000EF00;
/// Trigger PendSV exception.
pub const ICSR_PENDSVSET: i32 = 0x10000000;
/// Remove the pending state from the PendSV exception.
pub const ICSR_PENDSVCLR: i32 = 0x08000000;
/// SysCTick Clean pending
pub const ICSR_PENDSTCLR: i32 = 0x02000000;
/// AIRCR bit.31~16  VECTKEY
pub const AIRCR_VECTKEY: i32 = 0x05FA0000;
/// AIRCR bit.10~8   PRIGROUP
pub const AIRCR_PRIGROUP7: i32 = 0x00000700;
pub const AIRCR_PRIGROUP6: i32 = 0x00000600;
pub const AIRCR_PRIGROUP5: i32 = 0x00000500;
pub const AIRCR_PRIGROUP4: i32 = 0x00000400;
pub const AIRCR_PRIGROUP3: i32 = 0x00000300;
pub const AIRCR_PRIGROUP2: i32 = 0x00000200;
pub const AIRCR_PRIGROUP1: i32 = 0x00000100;
pub const AIRCR_PRIGROUP0: i32 = 0x00000000;
/// SysTick Control and Status
pub const SYST_CSR: u32 = 0xE000E010;
/// SysTick Reload value
pub const SYST_RVR: u32 = 0xE000E014;
/// SysTick Current value
pub const SYST_CVR: u32 = 0xE000E018;
pub const NVIC_ICTR: u32 = 0xE000E004;
pub const NVIC_ISER_BASE: u32 = 0xE000E100;
pub const NVIC_ICER_BASE: u32 = 0xE000E180;
pub const NVIC_ISPR_BASE: u32 = 0xE000E200;
pub const NVIC_ICPR_BASE: u32 = 0xE000E280;
pub const NVIC_IABR_BASE: u32 = 0xE000E300;
pub const NVIC_IPR_BASE: u32 = 0xE000E400;
#[cfg(target_arch = "arm")]
pub const FPU_CPACR: u32 = 0xE000ED88;
#[cfg(target_arch = "arm")]
pub const FPU_FPCCR: u32 = 0xE000EF34;
#[cfg(target_arch = "arm")]
pub const FPU_FPCAR: u32 = 0xE000EF38;
#[cfg(target_arch = "arm")]
pub const FPU_FPDSCR: u32 = 0xE000EF3C;
/// Enable FPU (CP10,CP11)
#[cfg(target_arch = "arm")]
pub const FPU_CPACR_FPUENABLE: i32 = 0x00F00000;
/// FPCCR.ASPEN
#[cfg(target_arch = "arm")]
pub const FPU_FPCCR_ASPEN: u32 = 0x80000000;
/// FPCCR.LSPEN
#[cfg(target_arch = "arm")]
pub const FPU_FPCCR_LSPEN: i32 = 0x40000000;
pub const MIN_SYS_STACK_SIZE: i32 = 128;
pub const DEFAULT_SYS_STKSZ: i32 = MIN_SYS_STACK_SIZE;
