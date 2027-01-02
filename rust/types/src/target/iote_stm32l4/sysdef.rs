// The constants of include/sys/sysdepend/iote_stm32l4/sysdef.h, which tools/gen_headers.py writes from this file.

use crate::target::stm32l4::sysdef::RCC_CFGR_SW_PLL;
use crate::target::stm32l4::sysdef::RCC_PLLCFGR_PLLSRC_HSE;

/// SYSCLK = PLL ,SYSCLK,HCLK not divided.
pub const RCC_CFGR_INIT: i32 = 0x00000000;
/// M = 2, N = 40, P = 7, Q = 2, R =2
pub const RCC_PLLCFGR_INIT: i32 = 0x00002810;
/// N = 32, P = 7, Q = 2, R =2
pub const RCC_PLLSAI1CFGR_INIT: i32 = 0x00002000;
/// N = 16, P = 7, Q = 2, R =2
pub const RCC_PLLSAI2CFGR_INIT: i32 = 0x00001000;
pub const RCC_CFGR_SW_INIT: i32 = RCC_CFGR_SW_PLL;
pub const RCC_PLLCFGR_PLLSRC_INIT: i32 = RCC_PLLCFGR_PLLSRC_HSE;
/// System clock
pub const SYSCLK: i32 = 80;
/// Peripheral clock (AHB)
pub const HCLK: i32 = SYSCLK;
/// Peripheral clock (APB1)
pub const PCLK1: i32 = HCLK;
/// Peripheral clock (APB2)
pub const PCLK2: i32 = HCLK;
/// System timer clock input (MHz)
pub const TMCLK: i32 = HCLK;
/// System timer clock input (kHz)
pub const TMCLK_KHz: i32 = TMCLK * 1000;
/// Maximum number for disabling
pub const LOWPOW_LIMIT: i32 = 0x7fff;
