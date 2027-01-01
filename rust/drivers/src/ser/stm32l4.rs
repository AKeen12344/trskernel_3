//! The STM32L4's USARTs and UARTs (was `ser_stm32l4.c`).

use core::sync::atomic::{AtomicU32, Ordering};

use trs_types::{ER, E_BUSY, E_OK, UB, UINT, UW};

use super::{failed, next_to_send, received, UNITS};
use crate::common::*;

/// USART1, 2, 3, UART4, 5
const BASE: [usize; UNITS] = [
    0x4001_3800,
    0x4000_4400,
    0x4000_4800,
    0x4000_4C00,
    0x4000_5000,
];
const INTERRUPT: [UINT; UNITS] = [37, 38, 39, 52, 53];
const PRIORITY: i32 = 5;

const CR1: usize = 0x00;
const CR2: usize = 0x04;
const CR3: usize = 0x08;
const BRR: usize = 0x0C;
const RQR: usize = 0x18;
const ISR: usize = 0x1C;
const ICR: usize = 0x20;
const RDR: usize = 0x24;
const TDR: usize = 0x28;

const CR1_UE: u32 = 1 << 0;
const CR1_RE: u32 = 1 << 2;
const CR1_TE: u32 = 1 << 3;
const CR1_RXNEIE: u32 = 1 << 5;
const CR1_TXEIE: u32 = 1 << 7;
const CR1_PEIE: u32 = 1 << 8;
/// Word length and parity: M1, M0, PCE, PS
const CR1_MODE: u32 = 1 << 28 | 1 << 12 | 1 << 10 | 1 << 9;
const CR2_STOP: u32 = 3 << 12;
const CR3_RTSE: u32 = 1 << 8;
const CR3_CTSE: u32 = 1 << 9;
const RQR_SBKRQ: u32 = 1 << 1;
/// The flow control bits of the mode (`DEV_SER_MODE_CTSEN` and `RTSEN`). They
/// are not where CR3 has them
const MODE_CTSEN: u32 = 0x8000;
const MODE_RTSEN: u32 = 0x4000;
const ISR_ERRORS: u32 = 0xF;
const ISR_RXNE: u32 = 1 << 5;
const ISR_TXE: u32 = 1 << 7;
const ICR_ALL: u32 = 0x0012_1BDF;

/// What the monitor leaves its port set to
const CR1_MONITOR: u32 = 0x0000_000D;
/// The unit the monitor uses (USART2), which is left running
const MONITOR_UNIT: Option<u32> = if cfg!(use_tmonitor) { Some(1) } else { None };

const RCC_APB1ENR1: usize = 0x4002_1058;
const RCC_APB2ENR: usize = 0x4002_1060;
const RCC_CCIPR: usize = 0x4002_1088;
const CCIPR_USART_SELECT: u32 = 0x3FF;

/// The clock of the ports, in Hz (`TMCLK`)
const CLOCK: u32 = 80_000_000;

static MODE: [AtomicU32; UNITS] = [const { AtomicU32::new(0) }; UNITS];
static DIVIDER: [AtomicU32; UNITS] = [const { AtomicU32::new(0) }; UNITS];

fn register_of(unit: u32, offset: usize) -> usize {
    BASE[unit as usize] + offset
}

unsafe extern "C" fn interrupt(intno: UINT) {
    let unit = match intno {
        37..=39 => intno - 37,
        52..=53 => intno - 52 + 3,
        _ => return ClearInt(intno),
    };
    let isr = read(register_of(unit, ISR));
    write(register_of(unit, ICR), ICR_ALL);
    ClearInt(intno);

    if isr & ISR_RXNE != 0 {
        let value = read(register_of(unit, RDR));
        received(unit, value as UB);
    }
    if isr & ISR_TXE != 0 {
        match next_to_send(unit) {
            Some(value) => write(register_of(unit, TDR), u32::from(value)),
            None => {
                let cr1 = register_of(unit, CR1);
                write(cr1, read(cr1) & !CR1_TXEIE);
            }
        }
    }
    if isr & ISR_ERRORS != 0 {
        failed(unit, isr & ISR_ERRORS);
    }
}

/// The mode takes effect at the next start.
pub fn set_mode(unit: u32, mode: UW) {
    MODE[unit as usize].store(mode, Ordering::Relaxed);
}

/// The speed, in bits per second, takes effect at the next start.
pub fn set_speed(unit: u32, speed: UW) {
    // A speed of 0 gives a divider of 0, as the processor's divide would
    let divider = CLOCK
        .wrapping_add(speed / 2)
        .checked_div(speed)
        .unwrap_or(0);
    DIVIDER[unit as usize].store(divider, Ordering::Relaxed);
}

pub unsafe fn start(unit: u32) {
    let mode = MODE[unit as usize].load(Ordering::Relaxed);
    let intno = INTERRUPT[unit as usize];

    write(register_of(unit, CR1), 0);
    write(register_of(unit, ICR), ICR_ALL);
    ClearInt(intno);
    EnableInt(intno, PRIORITY);

    write(register_of(unit, CR2), mode & CR2_STOP);
    let mut flow = 0;
    if mode & MODE_CTSEN != 0 {
        flow |= CR3_CTSE;
    }
    if mode & MODE_RTSEN != 0 {
        flow |= CR3_RTSE;
    }
    write(register_of(unit, CR3), flow);
    write(
        register_of(unit, BRR),
        DIVIDER[unit as usize].load(Ordering::Relaxed),
    );
    write(
        register_of(unit, CR1),
        CR1_RXNEIE | CR1_PEIE | (mode & CR1_MODE) | CR1_UE | CR1_RE | CR1_TE,
    );
}

unsafe fn disable(unit: u32) {
    let value = if MONITOR_UNIT == Some(unit) {
        CR1_MONITOR
    } else {
        0
    };
    write(register_of(unit, CR1), value);
}

pub unsafe fn stop(unit: u32) {
    DisableInt(INTERRUPT[unit as usize]);
    disable(unit);
}

/// Send a byte now, if the port is ready for one.
pub unsafe fn send(unit: u32, value: UB) -> ER {
    if read(register_of(unit, ISR)) & ISR_TXE == 0 {
        return E_BUSY;
    }
    write(register_of(unit, TDR), u32::from(value));
    set(register_of(unit, CR1), CR1_TXEIE);
    E_OK
}

/// Send a break after the byte now going out.
pub unsafe fn send_break(unit: u32) {
    write(register_of(unit, RQR), RQR_SBKRQ);
}

/// Clock the port and define its interrupt. Returns the interrupt, its
/// priority and the result.
pub unsafe fn init(unit: u32) -> (UINT, i32, ER) {
    replace(RCC_CCIPR, CCIPR_USART_SELECT, 0); // clocked by PCLK
    match unit {
        0 => set(RCC_APB2ENR, 1 << 14),
        _ => set(RCC_APB1ENR1, 1 << (16 + unit)),
    }
    disable(unit);
    let intno = INTERRUPT[unit as usize];
    (intno, PRIORITY, define_interrupt(intno, interrupt))
}
