// The constants of include/sys/sysdepend/cpu/stm32l4/sysdef.h, which tools/gen_headers.py writes from this file.

pub const INTERNAL_RAM_SIZE: i32 = 0x00018000;
pub const INTERNAL_RAM_START: i32 = 0x20000000;
pub const INTERNAL_RAM_END: i32 = INTERNAL_RAM_START + INTERNAL_RAM_SIZE;
pub const INITIAL_SP: i32 = INTERNAL_RAM_END;
pub const SYSCFG_BASE: i32 = 0x40010000;
pub const SYSCFG_MEMRMP: i32 = SYSCFG_BASE + 0x0000;
pub const SYSCFG_CFGR1: i32 = SYSCFG_BASE + 0x0004;
pub const SYSCFG_EXTICR1: i32 = SYSCFG_BASE + 0x0008;
pub const SYSCFG_EXTICR2: i32 = SYSCFG_BASE + 0x000C;
pub const SYSCFG_EXTICR3: i32 = SYSCFG_BASE + 0x0010;
pub const SYSCFG_EXTICR4: i32 = SYSCFG_BASE + 0x0014;
pub const SYSCFG_SCSR: i32 = SYSCFG_BASE + 0x0018;
pub const SYSCFG_CFGR2: i32 = SYSCFG_BASE + 0x001C;
pub const SYSCFG_SWPR: i32 = SYSCFG_BASE + 0x0020;
pub const SYSCFG_SKR: i32 = SYSCFG_BASE + 0x0024;
pub const SYSCFG_SWPR2: i32 = SYSCFG_BASE + 0x0028;
pub const FLASH_BASE: i32 = 0x40022000;
/// Flash access control register
pub const FLASH_ACR: i32 = FLASH_BASE + 0x0000;
/// Flash Power-down key register
pub const FLASH_PDKEYR: i32 = FLASH_BASE + 0x0004;
/// Flash key register
pub const FLASH_KEYR: i32 = FLASH_BASE + 0x0008;
/// Flash option key register
pub const FLASH_OPTKEYR: i32 = FLASH_BASE + 0x000C;
/// Flash status register
pub const FLASH_SR: i32 = FLASH_BASE + 0x0010;
/// Flash control register
pub const FLASH_CR: i32 = FLASH_BASE + 0x0014;
/// Flash ECC register
pub const FLASH_ECCR: i32 = FLASH_BASE + 0x0018;
/// Flash option register
pub const FLASH_OPTR: i32 = FLASH_BASE + 0x0020;
/// Flash PCROP1 Start address register
pub const FLASH_PCROP1SR: i32 = FLASH_BASE + 0x0024;
/// Flash PCROP1 End address register
pub const FLASH_PCROP1ER: i32 = FLASH_BASE + 0x0028;
/// Flash WRP1 area A address register
pub const FLASH_WRP1AR: i32 = FLASH_BASE + 0x002C;
/// Flash WRP1 area B address register
pub const FLASH_WRP1BR: i32 = FLASH_BASE + 0x0030;
/// Flash PCROP2 Start address register
pub const FLASH_PCROP2SR: i32 = FLASH_BASE + 0x0044;
/// Flash PCROP2 End address register
pub const FLASH_PCROP2ER: i32 = FLASH_BASE + 0x0048;
/// Flash WRP2 area A address register
pub const FLASH_WRP2AR: i32 = FLASH_BASE + 0x004C;
/// Flash WRP2 area B address register
pub const FLASH_WRP2BR: i32 = FLASH_BASE + 0x0050;
/// Flash configuration register
pub const FLASH_CFGR: i32 = FLASH_BASE + 0x0130;
/// Flash Power-down mode during Sleep or Low-power sleep mode
pub const FLASH_ACR_SLEEP_PD: i32 = 0x00004000;
/// Flash Power-down mode during Run or Low-power run mode
pub const FLASH_ACR_RUN_PD: i32 = 0x00002000;
/// Data cache reset
pub const FLASH_ACR_DCRST: i32 = 0x00001000;
/// Instruction cache reset
pub const FLASH_ACR_ICRST: i32 = 0x00000800;
/// Data cache enable
pub const FLASH_ACR_DCEN: i32 = 0x00000400;
/// Instruction cache enable
pub const FLASH_ACR_ICEN: i32 = 0x00000200;
/// Prefetch enable
pub const FLASH_ACR_PRFTEN: i32 = 0x00000100;
/// Latency
pub const FLASH_ACR_LATENCY_MASK: i32 = 0x00000007;
pub const PWR_BASE: i32 = 0x40007000;
/// Power control register 1
pub const PWR_CR1: i32 = PWR_BASE + 0x0000;
/// Power control register 2
pub const PWR_CR2: i32 = PWR_BASE + 0x0004;
/// Power control register 3
pub const PWR_CR3: i32 = PWR_BASE + 0x0008;
/// Power control register 4
pub const PWR_CR4: i32 = PWR_BASE + 0x000C;
/// Power status register 1
pub const PWR_SR1: i32 = PWR_BASE + 0x0010;
/// Power status register 2
pub const PWR_SR2: i32 = PWR_BASE + 0x0014;
/// Power status clear register
pub const PWR_SCR: i32 = PWR_BASE + 0x0018;
/// Power Port A pull-up   control register
pub const PWR_PUCRA: i32 = PWR_BASE + 0x0020;
/// Power Port A pull-down control register
pub const PWR_PDCRA: i32 = PWR_BASE + 0x0024;
/// Power Port B pull-up   control register
pub const PWR_PUCRB: i32 = PWR_BASE + 0x0028;
/// Power Port B pull-down control register
pub const PWR_PDCRB: i32 = PWR_BASE + 0x002C;
/// Power Port C pull-up   control register
pub const PWR_PUCRC: i32 = PWR_BASE + 0x0030;
/// Power Port C pull-down control register
pub const PWR_PDCRC: i32 = PWR_BASE + 0x0034;
/// Power Port D pull-up   control register
pub const PWR_PUCRD: i32 = PWR_BASE + 0x0038;
/// Power Port D pull-down control register
pub const PWR_PDCRD: i32 = PWR_BASE + 0x003C;
/// Power Port E pull-up   control register
pub const PWR_PUCRE: i32 = PWR_BASE + 0x0040;
/// Power Port E pull-down control register
pub const PWR_PDCRE: i32 = PWR_BASE + 0x0044;
/// Power Port F pull-up   control register
pub const PWR_PUCRF: i32 = PWR_BASE + 0x0048;
/// Power Port F pull-down control register
pub const PWR_PDCRF: i32 = PWR_BASE + 0x004C;
/// Power Port G pull-up   control register
pub const PWR_PUCRG: i32 = PWR_BASE + 0x0050;
/// Power Port G pull-down control register
pub const PWR_PDCRG: i32 = PWR_BASE + 0x0054;
/// Power Port H pull-up   control register
pub const PWR_PUCRH: i32 = PWR_BASE + 0x0058;
/// Power Port H pull-down control register
pub const PWR_PDCRH: i32 = PWR_BASE + 0x005C;
/// Power Port I pull-up   control register
pub const PWR_PUCRI: i32 = PWR_BASE + 0x0060;
/// Power Port I pull-down control register
pub const PWR_PDCRI: i32 = PWR_BASE + 0x0064;
/// Low-power mode
pub const PWR_CR1_LPR: i32 = 0x00004000;
/// Voltage scaling range selection
pub const PWR_CR1_VOS: i32 = 0x00000600;
/// Range 1
pub const PWR_CR1_VOS_RANGE1: i32 = 0x00000200;
/// Range 2
pub const PWR_CR1_VOS_RANGE2: i32 = 0x00000400;
/// Disable backup domain write protection
pub const PWR_CR1_DBP: i32 = 0x00000100;
/// Low-power mode selection
pub const PWR_CR1_LPMS: i32 = 0x00000007;
/// 000 : Stop 0 mode
pub const PWR_CR1_LPMS_STOP0: i32 = 0x00000000;
/// 001 : Stop 1 mode
pub const PWR_CR1_LPMS_STOP1: i32 = 0x00000001;
/// 010 : Stop 2 mode
pub const PWR_CR1_LPMS_STOP2: i32 = 0x00000002;
/// 011 : Sandby mode
pub const PWR_CR1_LPMS_STANDBY: i32 = 0x00000003;
/// 1xx : Shutdown mo
pub const PWR_CR1_LPMS_SHUTDOWN: i32 = 0x00000004;
/// set High Performance Range (Range1)
pub const PWR_CR1_INIT: i32 = PWR_CR1_VOS_RANGE1;
pub const RCC_BASE: i32 = 0x40021000;
/// Clock control register
pub const RCC_CR: i32 = RCC_BASE + 0x0000;
/// Internal clock sources calibration register
pub const RCC_ICSCR: i32 = RCC_BASE + 0x0004;
/// Clock configuration register
pub const RCC_CFGR: i32 = RCC_BASE + 0x0008;
/// PLL configuration register
pub const RCC_PLLCFGR: i32 = RCC_BASE + 0x000C;
/// PLLSAI1 configuration register
pub const RCC_PLLSAI1CFGR: i32 = RCC_BASE + 0x0010;
/// PLLSAI2 configuration register
pub const RCC_PLLSAI2CFGR: i32 = RCC_BASE + 0x0014;
/// Clock interrupt enable register
pub const RCC_CIER: i32 = RCC_BASE + 0x0018;
/// Clock interrupt flag register
pub const RCC_CIFR: i32 = RCC_BASE + 0x001C;
/// Clock interrupt clear register
pub const RCC_CICR: i32 = RCC_BASE + 0x0020;
/// AHB1 peripheral reset register
pub const RCC_AHB1RSTR: i32 = RCC_BASE + 0x0028;
/// AHB2 peripheral reset register
pub const RCC_AHB2RSTR: i32 = RCC_BASE + 0x002C;
/// AHB3 peripheral reset register
pub const RCC_AHB3RSTR: i32 = RCC_BASE + 0x0030;
/// APB1 peripheral reset register 1
pub const RCC_APB1RSTR1: i32 = RCC_BASE + 0x0038;
/// APB1 peripheral reset register 2
pub const RCC_APB1RSTR2: i32 = RCC_BASE + 0x003C;
/// APB2 peripheral reset register
pub const RCC_APB2RSTR: i32 = RCC_BASE + 0x0040;
/// AHB1 peripheral clock enable register
pub const RCC_AHB1ENR: i32 = RCC_BASE + 0x0048;
/// AHB2 peripheral clock enable register
pub const RCC_AHB2ENR: i32 = RCC_BASE + 0x004C;
/// AHB3 peripheral clock enable register
pub const RCC_AHB3ENR: i32 = RCC_BASE + 0x0050;
/// APB1 peripheral clock enable register 1
pub const RCC_APB1ENR1: i32 = RCC_BASE + 0x0058;
/// APB1 peripheral clock enable register 2
pub const RCC_APB1ENR2: i32 = RCC_BASE + 0x005C;
/// APB2 peripheral clock enable register
pub const RCC_APB2ENR: i32 = RCC_BASE + 0x0060;
/// AHB1 peripheral clocks enable in Sleep and Stop modes register
pub const RCC_AHB1SMENR: i32 = RCC_BASE + 0x0068;
/// AHB2 peripheral clocks enable in Sleep and Stop modes register
pub const RCC_AHB2SMENR: i32 = RCC_BASE + 0x006C;
/// AHB3 peripheral clocks enable in Sleep and Stop modes register
pub const RCC_AHB3SMENR: i32 = RCC_BASE + 0x0070;
/// APB1 peripheral clocks enable in Sleep and Stop modes register 1
pub const RCC_APB1SMENR1: i32 = RCC_BASE + 0x0078;
/// APB1 peripheral clocks enable in Sleep and Stop modes register 2
pub const RCC_APB1SMENR2: i32 = RCC_BASE + 0x007C;
/// APB2 peripheral clocks enable in Sleep and Stop modes register
pub const RCC_APB2SMENR: i32 = RCC_BASE + 0x0080;
/// Peripherals independent clock configuration register
pub const RCC_CCIPR: i32 = RCC_BASE + 0x0088;
/// Backup domain control register
pub const RCC_BDCR: i32 = RCC_BASE + 0x0090;
/// Control/status register
pub const RCC_CSR: i32 = RCC_BASE + 0x0094;
/// Clock recovery RC register
pub const RCC_CRRCR: i32 = RCC_BASE + 0x0098;
/// Peripherals independent clock configuration register
pub const RCC_CCIPR2: i32 = RCC_BASE + 0x009C;
/// SAI2 PLL clock ready flag
pub const RCC_CR_PLLSAI2RDY: i32 = 0x20000000;
/// SAI2 PLL enable
pub const RCC_CR_PLLSAI2ON: i32 = 0x10000000;
/// SAI1 PLL clock ready flag
pub const RCC_CR_PLLSAI1RDY: i32 = 0x08000000;
/// SAI1 PLL enable
pub const RCC_CR_PLLSAI1ON: i32 = 0x04000000;
/// Main PLL clock ready flag
pub const RCC_CR_PLLRDY: i32 = 0x02000000;
/// Main PLL enable
pub const RCC_CR_PLLON: i32 = 0x01000000;
/// Clock security system enable
pub const RCC_CR_CSSON: i32 = 0x00080000;
/// HSE crystal oscillator bypass
pub const RCC_CR_HSEBYP: i32 = 0x00040000;
/// HSE clock ready flag
pub const RCC_CR_HSERDY: i32 = 0x00020000;
/// HSE clock enable
pub const RCC_CR_HSEON: i32 = 0x00010000;
/// HSI16 automatic start from Stop
pub const RCC_CR_HSIASFS: i32 = 0x00000800;
/// HSI16 clock ready flag
pub const RCC_CR_HSIRDY: i32 = 0x00000400;
/// HSI16 always enable for peripheral kernels.
pub const RCC_CR_HSIKERON: i32 = 0x00000200;
/// HSI16 clock enable
pub const RCC_CR_HSION: i32 = 0x00000100;
/// MSI clock ranges
pub const RCC_CR_MSIRANGE: i32 = 0x000000F0;
/// MSI clock range selection
pub const RCC_CR_MSIRGSEL: i32 = 0x00000008;
/// MSI clock PLL enable
pub const RCC_CR_MSIPLLEN: i32 = 0x00000004;
/// MSI clock ready flag
pub const RCC_CR_MSIRDY: i32 = 0x00000002;
/// MSI clock enable
pub const RCC_CR_MSION: i32 = 0x00000001;
/// around 100 KHz
pub const RCC_CR_MSIRANGE_100K: i32 = 0x00000000;
/// around 200 KHz
pub const RCC_CR_MSIRANGE_200K: i32 = 0x00000010;
/// around 400 KHz
pub const RCC_CR_MSIRANGE_400K: i32 = 0x00000020;
/// around 800 KHz
pub const RCC_CR_MSIRANGE_800K: i32 = 0x00000030;
/// around   1 MHz
pub const RCC_CR_MSIRANGE_1M: i32 = 0x00000040;
/// around   2 MHz
pub const RCC_CR_MSIRANGE_2M: i32 = 0x00000050;
/// around   4 MHz
pub const RCC_CR_MSIRANGE_4M: i32 = 0x00000060;
/// around   8 MHz
pub const RCC_CR_MSIRANGE_8M: i32 = 0x00000070;
/// around  16 MHz
pub const RCC_CR_MSIRANGE_16M: i32 = 0x00000080;
/// around  24 MHz
pub const RCC_CR_MSIRANGE_24M: i32 = 0x00000090;
/// around  32 MHz
pub const RCC_CR_MSIRANGE_32M: i32 = 0x000000A0;
/// around  48 MHz
pub const RCC_CR_MSIRANGE_48M: i32 = 0x000000B0;
/// Microcontroller clock output prescaler
pub const RCC_CFGR_MCOPRE: i32 = 0x70000000;
/// Microcontroller clock output
pub const RCC_CFGR_MCOSEL: i32 = 0x0F000000;
/// Wakeup from Stop and CSS backup clock selection
pub const RCC_CFGR_STOPWUCK: i32 = 0x00008000;
/// APB high-speed prescaler (APB2)
pub const RCC_CFGR_PPRE2: i32 = 0x00003800;
/// APB low-speed prescaler (APB1)
pub const RCC_CFGR_PPRE1: i32 = 0x00000700;
/// AHB prescaler
pub const RCC_CFGR_HPRE: i32 = 0x000000F0;
/// System clock switch status
pub const RCC_CFGR_SWS: i32 = 0x0000000C;
/// System clock switch
pub const RCC_CFGR_SW: i32 = 0x00000003;
/// MSI used for system clock
pub const RCC_CFGR_SWS_MSI: i32 = 0x00000000;
/// HSI16 used for system clock
pub const RCC_CFGR_SWS_HSI16: i32 = 0x00000004;
/// HSE used for system clock
pub const RCC_CFGR_SWS_HSE: i32 = 0x00000008;
/// PLL used for system clock
pub const RCC_CFGR_SWS_PLL: i32 = 0x0000000C;
/// Use MSI for system clock
pub const RCC_CFGR_SW_MSI: i32 = 0x00000000;
/// Use HSI16 for system clock
pub const RCC_CFGR_SW_HSI16: i32 = 0x00000001;
/// Use HSE for system clock
pub const RCC_CFGR_SW_HSE: i32 = 0x00000002;
/// Use PLL for system clock
pub const RCC_CFGR_SW_PLL: i32 = 0x00000003;
/// Main PLL division factor for PLLCLK (system clock)
pub const RCC_PLLCFGR_PLLR: i32 = 0x06000000;
/// Main PLL PLLCLK output enable
pub const RCC_PLLCFGR_PLLREN: i32 = 0x01000000;
/// Main PLL division factor for PLL48M1CLK (48 MHz clock).
pub const RCC_PLLCFGR_PLLQ: i32 = 0x00600000;
/// Main PLL PLL48M1CLK output enable
pub const RCC_PLLCFGR_PLLQEN: i32 = 0x00100000;
/// Main PLL division factor for PLLSAI3CLK (SAI1 and SAI2 clock).
pub const RCC_PLLCFGR_PLLP: i32 = 0x00020000;
/// Main PLL PLLSAI3CLK output enable
pub const RCC_PLLCFGR_PLLPEN: i32 = 0x00010000;
/// Main PLL multiplication factor for VCO
pub const RCC_PLLCFGR_PLLN: i32 = 0x00007F00;
/// Division factor for the main PLLinput clock
pub const RCC_PLLCFGR_PLLM: i32 = 0x000000F0;
/// Main PLL entry clock source
pub const RCC_PLLCFGR_PLLSRC: i32 = 0x00000003;
/// No clock
pub const RCC_PLLCFGR_PLLSRC_NON: i32 = 0x00000000;
/// Use MSI for system clock
pub const RCC_PLLCFGR_PLLSRC_MSI: i32 = 0x00000001;
/// Use HSI16 for system clock
pub const RCC_PLLCFGR_PLLSRC_HSI: i32 = 0x00000002;
/// Use HSE for system clock
pub const RCC_PLLCFGR_PLLSRC_HSE: i32 = 0x00000003;
/// Low power timer 1 clock enable
pub const RCC_APB1ENR1_LPTIM1EN: u32 = 0x80000000;
/// OPAMP interface clock enable
pub const RCC_APB1ENR1_OPAMPEN: i32 = 0x40000000;
/// DAC1 interface clock enable
pub const RCC_APB1ENR1_DAC1EN: i32 = 0x20000000;
/// Power interface clock enable
pub const RCC_APB1ENR1_PWREN: i32 = 0x10000000;
/// CAN1 clock enable
pub const RCC_APB1ENR1_CAN1EN: i32 = 0x02000000;
/// Clock Recovery System clock enable
pub const RCC_APB1ENR1_CRSEN: i32 = 0x01000000;
/// I2C3 clock enable
pub const RCC_APB1ENR1_I2C3EN: i32 = 0x00800000;
/// I2C2 clock enable
pub const RCC_APB1ENR1_I2C2EN: i32 = 0x00400000;
/// I2C1 clock enable
pub const RCC_APB1ENR1_I2C1EN: i32 = 0x00200000;
/// UART5 clock enable
pub const RCC_APB1ENR1_UART5EN: i32 = 0x00100000;
/// UART4 clock enable
pub const RCC_APB1ENR1_UART4EN: i32 = 0x00080000;
/// USART3 clock enable
pub const RCC_APB1ENR1_USART3EN: i32 = 0x00040000;
/// USART2 clock enable
pub const RCC_APB1ENR1_USART2EN: i32 = 0x00020000;
/// SPI3 clock enable
pub const RCC_APB1ENR1_SPI3EN: i32 = 0x00008000;
/// SPI2 clock enable
pub const RCC_APB1ENR1_SPI2EN: i32 = 0x00004000;
/// Window watchdog clock enable
pub const RCC_APB1ENR1_WWDGEN: i32 = 0x00000800;
/// RTC APB clock enable
pub const RCC_APB1ENR1_RTCAPBEN: i32 = 0x00000400;
/// TIM7 timer clock enable
pub const RCC_APB1ENR1_TIM7EN: i32 = 0x00000020;
/// TIM6 timer clock enable
pub const RCC_APB1ENR1_TIM6EN: i32 = 0x00000010;
/// TIM5 timer clock enable
pub const RCC_APB1ENR1_TIM5EN: i32 = 0x00000008;
/// TIM4 timer clock enable
pub const RCC_APB1ENR1_TIM4EN: i32 = 0x00000004;
/// TIM3 timer clock enable
pub const RCC_APB1ENR1_TIM3EN: i32 = 0x00000002;
/// TIM2 timer clock enable
pub const RCC_APB1ENR1_TIM2EN: i32 = 0x00000001;
/// Low power timer 2 clock enable
pub const RCC_APB1ENR2_LPTIM2EN: i32 = 0x00000020;
/// Single wire protocol clock enable
pub const RCC_APB1ENR2_SWPMI1EN: i32 = 0x00000004;
/// I2C4 clock enable
pub const RCC_APB1ENR2_I2C4EN: i32 = 0x00000002;
/// Low power UART 1 clock enable
pub const RCC_APB1ENR2_LPUART1EN: i32 = 0x00000001;
/// DFSDM 1 Timer clock enable
pub const RCC_APB2ENR_DFSDM1EN: i32 = 0x01000000;
/// SAI 2 clock enable
pub const RCC_APB2ENR_SAI2EN: i32 = 0x00400000;
/// SAI1 clock enable
pub const RCC_APB2ENR_SAI1EN: i32 = 0x00200000;
/// TIM 17 Enable timer clock
pub const RCC_APB2ENR_TIM17EN: i32 = 0x00040000;
/// TIM16 Enable timer clock
pub const RCC_APB2ENR_TIM16EN: i32 = 0x00020000;
/// TIM 15 Enable timer clock
pub const RCC_APB2ENR_TIM15EN: i32 = 0x00010000;
/// USART1 clock enable
pub const RCC_APB2ENR_USART1EN: i32 = 0x00004000;
/// TIM 8 Timer clock enable
pub const RCC_APB2ENR_TIM8EN: i32 = 0x00002000;
/// SPI 1 clock enable
pub const RCC_APB2ENR_SPI1EN: i32 = 0x00001000;
/// TIM1 Enable timer clock
pub const RCC_APB2ENR_TIM1EN: i32 = 0x00000800;
/// Enable SDMMC clock
pub const RCC_APB2ENR_SDMMC1EN: i32 = 0x00000400;
/// Enable Firewall Clock
pub const RCC_APB2ENR_FWEN: i32 = 0x00000080;
/// SYSCFG + COMP + VREFBUF clock enable
pub const RCC_APB2ENR_SYSCFGEN: i32 = 0x00000001;
/// GPIOA clock enable
pub const RCC_AHB2ENR_GPIOAEN: i32 = 0x00000001;
/// GPIOB clock enable
pub const RCC_AHB2ENR_GPIOBEN: i32 = 0x00000002;
/// GPIOC clock enable
pub const RCC_AHB2ENR_GPIOCEN: i32 = 0x00000004;
/// GPIOD clock enable
pub const RCC_AHB2ENR_GPIODEN: i32 = 0x00000008;
/// GPIOE clock enable
pub const RCC_AHB2ENR_GPIOEEN: i32 = 0x00000010;
/// GPIOF clock enable
pub const RCC_AHB2ENR_GPIOFEN: i32 = 0x00000020;
/// GPIOG clock enable
pub const RCC_AHB2ENR_GPIOGEN: i32 = 0x00000040;
/// GPIOH clock enable
pub const RCC_AHB2ENR_GPIOHEN: i32 = 0x00000080;
/// GPIOI clock enable
pub const RCC_AHB2ENR_GPIOIEN: i32 = 0x00000100;
/// ADC clock enable
pub const RCC_AHB2ENR_ADCEN: i32 = 0x00002000;
/// USART clock select
pub const RCC_CCIPR_USARTxSEL: i32 = 0x000003FF;
/// LPUART1 clock select
pub const RCC_CCIPR_LPUART1SEL: i32 = 0x00000C00;
/// I2Cx clock select
pub const RCC_CCIPR_I2CxSEL: i32 = 0x0003F000;
/// LPTIMx clock select
pub const RCC_CCIPR_LPTIMxSEL: i32 = 0x003C0000;
/// SAIx clock select
pub const RCC_CCIPR_SAIxSEL: i32 = 0x03C00000;
/// CLK48 clock select
pub const RCC_CCIPR_CLK48SEL: i32 = 0x0C000000;
/// ADC clock select
pub const RCC_CCIPR_ADCSEL: i32 = 0x30000000;
/// SWPMI1 clock select
pub const RCC_CCIPR_SWPMI1SEL: i32 = 0x40000000;
/// DFSDM1 clock select
pub const RCC_CCIPR_DFSDM1SEL: u32 = 0x80000000;
pub const MIN_TIMER_PERIOD: i32 = 1;
pub const MAX_TIMER_PERIOD: i32 = 50;
/// Number of Interrupt vectors
pub const N_INTVEC: i32 = 82;
/// Number of System Exceptions
pub const N_SYSVEC: i32 = 16;
pub const INTPRI_BITWIDTH: i32 = 4;
/// Highest Ext. interrupt level
pub const INTPRI_MAX_EXTINT_PRI: i32 = 1;
/// SVCall
pub const INTPRI_SVC: i32 = 0;
/// SysTick
pub const INTPRI_SYSTICK: i32 = 1;
/// PendSV
pub const INTPRI_PENDSV: i32 = 15;
pub const TIMER_INTLEVEL: i32 = 0;
pub const EXTI_BASE: i32 = 0x40010400;
pub const EXTI_IMR1: i32 = EXTI_BASE + 0x00;
pub const EXTI_EMR1: i32 = EXTI_BASE + 0x04;
pub const EXTI_RTSR1: i32 = EXTI_BASE + 0x08;
pub const EXTI_FTSR1: i32 = EXTI_BASE + 0x0C;
pub const EXTI_SWIER1: i32 = EXTI_BASE + 0x10;
pub const EXTI_PR1: i32 = EXTI_BASE + 0x14;
pub const EXTI_IMR2: i32 = EXTI_BASE + 0x20;
pub const EXTI_EMR2: i32 = EXTI_BASE + 0x24;
pub const EXTI_RTSR2: i32 = EXTI_BASE + 0x28;
pub const EXTI_FTSR2: i32 = EXTI_BASE + 0x2C;
pub const EXTI_SWIER2: i32 = EXTI_BASE + 0x30;
pub const EXTI_PR2: i32 = EXTI_BASE + 0x34;
pub const GPIOA_BASE: i32 = 0x48000000;
pub const GPIOB_BASE: i32 = 0x48000400;
pub const GPIOC_BASE: i32 = 0x48000800;
pub const GPIOD_BASE: i32 = 0x48000C00;
pub const GPIOE_BASE: i32 = 0x48001000;
pub const GPIOF_BASE: i32 = 0x48000400;
pub const GPIOG_BASE: i32 = 0x48000800;
pub const GPIOH_BASE: i32 = 0x48000C00;
pub const GPIOI_BASE: i32 = 0x48002000;
pub const CPU_HAS_PTMR: i32 = 1;
pub const TIM2_BASE: i32 = 0x40000000;
pub const TIM3_BASE: i32 = 0x40000400;
pub const TIM4_BASE: i32 = 0x40000800;
pub const TIM5_BASE: i32 = 0x40000C00;
pub const TIM6_BASE: i32 = 0x40001000;
pub const TIM7_BASE: i32 = 0x40001400;
pub const TIMxCR1: i32 = 0x00;
pub const TIMxCR2: i32 = 0x04;
pub const TIMxSMCR: i32 = 0x08;
pub const TIMxDIER: i32 = 0x0C;
pub const TIMxSR: i32 = 0x10;
pub const TIMxEGR: i32 = 0x14;
pub const TIMxCCMR1: i32 = 0x18;
pub const TIMxCCMR2: i32 = 0x1C;
pub const TIMxCCER: i32 = 0x20;
pub const TIMxCNT: i32 = 0x24;
pub const TIMxPSC: i32 = 0x28;
pub const TIMxARR: i32 = 0x2C;
pub const TIMxCCR1: i32 = 0x34;
pub const TIMxCCR2: i32 = 0x38;
pub const TIMxCCR3: i32 = 0x3C;
pub const TIMxCCR4: i32 = 0x40;
pub const TIMxDCR: i32 = 0x48;
pub const TIMxDMAR: i32 = 0x4C;
pub const TIMxOR1: i32 = 0x50;
pub const TIMxOR2: i32 = 0x60;
pub const TIMxCR1_CEN: i32 = 1 << 0;
pub const TIMxCR1_OPM: i32 = 1 << 3;
pub const TIMxCR1_DIR: i32 = 1 << 4;
pub const TIMxDIER_UIE: i32 = 1 << 0;
pub const TIMxSR_UIF: i32 = 1 << 0;
pub const TIMxEGR_UG: i32 = 1 << 0;
pub const TIM2PSC_PSC_INIT: i32 = 0;
pub const TIM3PSC_PSC_INIT: i32 = 0;
pub const TIM4PSC_PSC_INIT: i32 = 0;
pub const TIM5PSC_PSC_INIT: i32 = 0;
pub const INTNO_TIM2: i32 = 28;
pub const INTNO_TIM3: i32 = 29;
pub const INTNO_TIM4: i32 = 30;
pub const INTNO_TIM5: i32 = 50;
pub const INTPRI_TIM2: i32 = 5;
pub const INTPRI_TIM3: i32 = 5;
pub const INTPRI_TIM4: i32 = 5;
pub const INTPRI_TIM5: i32 = 5;
pub const PTMR_MAX_CNT16: i32 = 0x0000FFFF;
pub const PTMR_MAX_CNT32: u32 = 0xFFFFFFFF;
pub const CPU_HAS_FPU: i32 = 1;
pub const CPU_HAS_DSP: i32 = 0;
#[cfg(use_fpu)]
pub const NUM_COPROCESSOR: i32 = 1;
#[cfg(not(use_fpu))]
pub const NUM_COPROCESSOR: i32 = 0;
