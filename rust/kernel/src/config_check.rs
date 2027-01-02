//! Configurations that cannot work are refused when the kernel is built.

use trs_types::config::*;
#[cfg(target_arch = "riscv32")]
use trs_types::target::esp32c6::sysdef as cpu;
#[cfg(target_arch = "arm")]
use trs_types::target::stm32l4::sysdef as cpu;

const _: () = assert!(
    CNF_TIMER_PERIOD >= cpu::MIN_TIMER_PERIOD && CNF_TIMER_PERIOD <= cpu::MAX_TIMER_PERIOD,
    "CNF_TIMER_PERIOD is out of range"
);
const _: () = assert!(
    CNF_MAX_TSKPRI >= 16,
    "the maximum task priority must be 16 or higher"
);
const _: () = assert!(
    USE_PTMR == 0 || cpu::CPU_HAS_PTMR != 0,
    "USE_PTMR cannot be specified"
);
const _: () = assert!(
    USE_FPU == 0 || cpu::CPU_HAS_FPU != 0,
    "USE_FPU cannot be specified"
);
const _: () = assert!(
    USE_DSP == 0 || cpu::CPU_HAS_DSP != 0,
    "USE_DSP cannot be specified"
);
