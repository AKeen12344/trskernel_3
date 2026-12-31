//! The STM32L4's three A/D converters (was `adc_stm32l4.c`).

use core::ptr::{addr_of_mut, read_volatile, write_volatile};

use trs_types::{ER, E_OK, E_PAR, E_TMOUT, ID, INT, TMO, TSK_SELF, UINT, UW, W};

use crate::common::*;

extern "C" {
    fn tk_can_wup(tskid: ID) -> INT;
}

const BASE: [usize; 3] = [0x5004_0000, 0x5004_0100, 0x5004_0200];
const CCR: usize = 0x5004_0308;
/// ADC1 and 2 share one interrupt; ADC3 has its own
const INTERRUPT_1_2: UINT = 18;
const INTERRUPT_3: UINT = 47;
const PRIORITY: i32 = 5;
const TIMEOUT: TMO = 1000;
const CHANNELS: i32 = 19;
const MAX_SEQUENCE: i32 = 16;

const ISR: usize = 0x00;
const IER: usize = 0x04;
const CR: usize = 0x08;
const SMPR1: usize = 0x14;
const SMPR2: usize = 0x18;
const SQR1: usize = 0x30;
const DR: usize = 0x40;

const ISR_ADRDY: u32 = 1 << 0;
const ISR_EOC: u32 = 1 << 2;
const ISR_EOS: u32 = 1 << 3;
const IER_ADRDYIE: u32 = 1 << 0;
const IER_EOCIE: u32 = 1 << 2;
const CR_ADEN: u32 = 1 << 0;
const CR_ADDIS: u32 = 1 << 1;
const CR_ADSTART: u32 = 1 << 2;
const CR_ADVREGEN: u32 = 1 << 28;
const CR_ADCAL: u32 = 1 << 31;

const RCC_PLLSAI1CFGR: usize = 0x4002_1010;
const RCC_AHB2ENR: usize = 0x4002_104C;
const RCC_CCIPR: usize = 0x4002_1088;
const CCIPR_ADC_SELECT: u32 = 0x3000_0000;
const AHB2ENR_ADC: u32 = 0x2000;
/// Clock the converters from PLLSAI1
const CLOCK_SOURCE: u32 = 1;
/// Asynchronous clock, divided by the prescaler setting 10
const COMMON_CONTROL: u32 = 10 << 18;

/// A converter's state, shared with the interrupt handler.
struct Converter {
    waiting: ID,
    next: *mut UW,
    count: W,
}

static mut CONVERTERS: [Converter; 3] = [const {
    Converter {
        waiting: 0,
        next: core::ptr::null_mut(),
        count: 0,
    }
}; 3];

unsafe fn converter(unit: u32) -> *mut Converter {
    addr_of_mut!(CONVERTERS)
        .cast::<Converter>()
        .add(unit as usize)
}

unsafe fn set_waiting(unit: u32, task: ID) {
    write_volatile(addr_of_mut!((*converter(unit)).waiting), task);
}

fn register_of(unit: u32, offset: usize) -> usize {
    BASE[unit as usize] + offset
}

fn interrupt_of(unit: u32) -> UINT {
    if unit == 2 {
        INTERRUPT_3
    } else {
        INTERRUPT_1_2
    }
}

unsafe extern "C" fn interrupt(intno: UINT) {
    let unit = if intno == INTERRUPT_3 {
        2
    } else if read(register_of(0, ISR)) != 0 {
        0
    } else if read(register_of(1, ISR)) != 0 {
        1
    } else {
        return ClearInt(intno);
    };
    let c = converter(unit);

    let isr = read(register_of(unit, ISR));
    if isr & (ISR_ADRDY | ISR_EOS) != 0 {
        let waiting = read_volatile(addr_of_mut!((*c).waiting));
        if waiting != 0 {
            tk_wup_tsk(waiting);
        }
    }
    if isr & ISR_EOC != 0 {
        let next = read_volatile(addr_of_mut!((*c).next));
        *next = read(register_of(unit, DR));
        write_volatile(addr_of_mut!((*c).next), next.add(1));
        let count = read_volatile(addr_of_mut!((*c).count));
        write_volatile(addr_of_mut!((*c).count), count.wrapping_add(1));
    }
    write(register_of(unit, ISR), isr);
    ClearInt(intno);
}

/// The number of channels from `channel` up.
pub fn channels_from(channel: UW) -> W {
    (CHANNELS as u32).wrapping_sub(channel).cast_signed().max(0)
}

/// Convert `size` channels from `channel` into `buf`. Returns the number
/// converted, or an error.
pub unsafe fn convert(unit: u32, channel: INT, size: INT, buf: *mut UW) -> W {
    if channel >= CHANNELS || size > MAX_SEQUENCE || channel.wrapping_add(size) > CHANNELS {
        return E_PAR;
    }
    let mut sequence = register_of(unit, SQR1);
    write(sequence, size.wrapping_sub(1) as u32);

    // As in the C, the channels are packed every 6 bits from bit 6, moving on
    // only past bit 31. That is wrong from the fifth channel, which belongs at
    // the start of the next register
    let mut next_channel = channel as u32;
    let mut position = 6;
    let mut left = size;
    while left != 0 {
        set(sequence, next_channel << position);
        next_channel = next_channel.wrapping_add(1);
        position += 6;
        if position >= 32 {
            position = 0;
            sequence += 4;
            write(sequence, 0);
        }
        left = left.wrapping_sub(1);
    }

    let c = converter(unit);
    set_waiting(unit, tk_get_tid());
    write_volatile(addr_of_mut!((*c).next), buf);
    write_volatile(addr_of_mut!((*c).count), 0);

    tk_can_wup(TSK_SELF);
    write(register_of(unit, CR), CR_ADSTART | CR_ADVREGEN);
    let err = tk_slp_tsk(TIMEOUT);
    set_waiting(unit, 0);

    if err < E_OK {
        err
    } else {
        read_volatile(addr_of_mut!((*c).count))
    }
}

/// Enable a converter and wait until it is ready.
pub unsafe fn open(unit: u32) -> ER {
    write(register_of(unit, SMPR1), 0);
    write(register_of(unit, SMPR2), 0);

    write(register_of(unit, ISR), 0x7FF);
    write(register_of(unit, IER), IER_ADRDYIE | IER_EOCIE);
    EnableInt(interrupt_of(unit), PRIORITY);

    set_waiting(unit, tk_get_tid());
    let isr = read(register_of(unit, ISR));
    write(register_of(unit, ISR), isr);
    write(register_of(unit, CR), CR_ADEN | CR_ADVREGEN);

    let err = tk_slp_tsk(TIMEOUT);
    set_waiting(unit, 0);
    if err < E_OK {
        E_TMOUT
    } else {
        err
    }
}

pub unsafe fn close(unit: u32) {
    DisableInt(interrupt_of(unit));
    write(register_of(unit, CR), CR_ADDIS);
    while read(register_of(unit, ISR)) & ISR_ADRDY != 0 {}
}

/// Clock, power up and calibrate a converter, and define its interrupt.
pub unsafe fn init(unit: u32) -> ER {
    set(RCC_PLLSAI1CFGR, 1 << 24);
    replace(RCC_CCIPR, CCIPR_ADC_SELECT, CLOCK_SOURCE << 28);
    set(RCC_AHB2ENR, AHB2ENR_ADC);

    write(register_of(unit, CR), 0);
    write(register_of(unit, CR), CR_ADVREGEN);
    write(CCR, COMMON_CONTROL);

    write(register_of(unit, CR), CR_ADVREGEN | CR_ADCAL);
    while read(register_of(unit, CR)) & CR_ADCAL != 0 {}

    define_interrupt(interrupt_of(unit), interrupt)
}
