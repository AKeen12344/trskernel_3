//! The STM32L4's I2C ports (was `i2c_stm32l4.c`). The interrupt handlers move
//! the bytes while the task sleeps.

use core::cell::UnsafeCell;
use core::ptr::{addr_of_mut, read_volatile, write_volatile};

use trs_kernel::cpu::interrupts_disabled;
use trs_types::{ER, E_IO, E_OK, ID, TMO, UB, UINT, UW};

use super::{T_I2C_EXEC, UNITS};
use crate::common::*;

extern "C" {
    fn tk_dly_tsk(dlytim: u32) -> ER;
}

const BASE: [usize; 3] = [0x4000_5400, 0x4000_5800, 0x4000_5C00];
/// The event interrupts; each error interrupt is the next number
const INTERRUPT: [UINT; 3] = [31, 33, 72];
const PRIORITY: i32 = 5;
const TIMEOUT: TMO = 1000;
/// Standard mode, 100 kHz
const TIMING: u32 = 0x1090_9CEC;

const CR1: usize = 0x00;
const CR2: usize = 0x04;
const TIMINGR: usize = 0x10;
const ISR: usize = 0x18;
const ICR: usize = 0x1C;
const RXDR: usize = 0x24;
const TXDR: usize = 0x28;

const CR1_PE: u32 = 1 << 0;
const CR1_TXIE: u32 = 1 << 1;
const CR1_RXIE: u32 = 1 << 2;
const CR1_NACKIE: u32 = 1 << 4;
const CR1_TCIE: u32 = 1 << 6;
const CR1_ERRIE: u32 = 1 << 7;
const CR2_RD_WRN: u32 = 1 << 10;
const CR2_START: u32 = 1 << 13;
const CR2_AUTOEND: u32 = 1 << 25;
const ISR_TXIS: u32 = 1 << 1;
const ISR_RXNE: u32 = 1 << 2;
const ISR_NACKF: u32 = 1 << 4;
const ISR_TC: u32 = 1 << 6;
const ISR_BUSY: u32 = 1 << 15;
const ICR_ALL: u32 = 0x0000_3F38;

const RCC_APB1ENR1: usize = 0x4002_1058;
const RCC_CCIPR: usize = 0x4002_1088;
const CCIPR_I2C_SELECT: u32 = 0x3F000;

// The stage of a transfer
const START: u32 = 0;
const STOP: u32 = 3;
const SEND: u32 = 4;
const RECEIVE: u32 = 5;

/// A transfer, shared between the task and the interrupt handlers.
#[repr(C)]
struct Transfer {
    waiting: ID,
    state: u32,
    address: UW,
    error: ER,
    to_send: u32,
    to_receive: u32,
    send: *const UB,
    receive: *mut UB,
}

struct Transfers(UnsafeCell<[Transfer; UNITS as usize]>);

// SAFETY: one task uses a unit at a time (mSDI locks it), with its handlers
unsafe impl Sync for Transfers {}

static TRANSFERS: Transfers = Transfers(UnsafeCell::new(
    [const {
        Transfer {
            waiting: 0,
            state: 0,
            address: 0,
            error: 0,
            to_send: 0,
            to_receive: 0,
            send: core::ptr::null(),
            receive: core::ptr::null_mut(),
        }
    }; UNITS as usize],
));

unsafe fn transfer(unit: u32) -> *mut Transfer {
    TRANSFERS.0.get().cast::<Transfer>().add(unit as usize)
}

macro_rules! load {
    ($t:ident . $field:ident) => {
        read_volatile(addr_of_mut!((*$t).$field))
    };
}

macro_rules! store {
    ($t:ident . $field:ident = $value:expr) => {
        write_volatile(addr_of_mut!((*$t).$field), $value)
    };
}

fn register_of(unit: u32, offset: usize) -> usize {
    BASE[unit as usize] + offset
}

fn unit_of(intno: UINT) -> Option<u32> {
    INTERRUPT.iter().position(|&n| n == intno).map(|i| i as u32)
}

unsafe fn wake(t: *mut Transfer) {
    let waiting = load!(t.waiting);
    if waiting != 0 {
        tk_wup_tsk(waiting);
        store!(t.waiting = 0);
    }
}

unsafe extern "C" fn on_event(intno: UINT) {
    let Some(unit) = unit_of(intno) else {
        return ClearInt(intno);
    };
    let t = transfer(unit);
    let cr1 = register_of(unit, CR1);
    let isr = read(register_of(unit, ISR));
    let mut finished = false;

    if isr & ISR_NACKF != 0 {
        store!(t.error = E_IO);
        finished = true;
    } else if isr & ISR_TXIS != 0 {
        let data = load!(t.send);
        write(register_of(unit, TXDR), u32::from(*data));
        store!(t.send = data.add(1));
        let left = load!(t.to_send).wrapping_sub(1);
        store!(t.to_send = left);
        if left == 0 {
            if load!(t.to_receive) == 0 {
                write(cr1, CR1_PE);
                store!(t.state = STOP);
                finished = true;
            } else {
                write(cr1, CR1_PE | CR1_TCIE | CR1_RXIE | CR1_NACKIE | CR1_ERRIE);
            }
        }
    } else if isr & ISR_TC != 0 {
        write(cr1, CR1_PE | CR1_RXIE | CR1_NACKIE | CR1_ERRIE);
        store!(t.state = START);
        finished = true;
    } else if isr & ISR_RXNE != 0 {
        let data = load!(t.receive);
        *data = read(register_of(unit, RXDR)) as UB;
        store!(t.receive = data.add(1));
        let left = load!(t.to_receive).wrapping_sub(1);
        store!(t.to_receive = left);
        if left == 0 {
            write(cr1, CR1_PE);
            store!(t.state = STOP);
            finished = true;
        }
    } else {
        write(cr1, CR1_PE);
        store!(t.error = E_IO);
    }

    write(register_of(unit, ICR), ICR_ALL);
    ClearInt(intno);

    if finished {
        wake(t);
    }
}

unsafe extern "C" fn on_error(intno: UINT) {
    // As in the C, the event interrupt is the one cleared
    let intno = intno - 1;
    let Some(unit) = unit_of(intno) else {
        return;
    };
    let t = transfer(unit);
    write(register_of(unit, ICR), ICR_ALL);
    ClearInt(intno);
    write(register_of(unit, CR1), CR1_PE);
    store!(t.error = E_IO);
    wake(t);
}

/// Run the transfer that has been set up. Returns `E_OK` or an error.
unsafe fn run(unit: u32) -> ER {
    let t = transfer(unit);
    store!(t.error = E_OK);
    store!(t.waiting = 0);
    write(
        register_of(unit, CR1),
        CR1_PE | CR1_TXIE | CR1_RXIE | CR1_NACKIE | CR1_ERRIE,
    );

    let err = loop {
        let err = load!(t.error);
        if err != E_OK {
            break err;
        }
        match load!(t.state) {
            START => interrupts_disabled(|| {
                let cr2 = register_of(unit, CR2);
                let mut control = load!(t.address) << 1;
                let (to_send, to_receive) = (load!(t.to_send), load!(t.to_receive));
                if to_send > 0 {
                    control |= to_send << 16;
                    if to_receive == 0 {
                        control |= CR2_AUTOEND;
                    }
                    write(cr2, control);
                    store!(t.state = SEND);
                } else {
                    control |= to_receive << 16 | CR2_RD_WRN | CR2_AUTOEND;
                    store!(t.state = RECEIVE);
                    write(cr2, control);
                }
                write(cr2, control | CR2_START);
            }),
            STOP => {
                while read(register_of(unit, ISR)) & ISR_BUSY != 0 {
                    tk_dly_tsk(1);
                }
            }
            _ => {}
        }
        if load!(t.state) == STOP {
            break E_OK;
        }
        store!(t.waiting = tk_get_tid());
        let err = tk_slp_tsk(TIMEOUT);
        if err < E_OK {
            break err;
        }
    };
    write(register_of(unit, CR1), 0);
    err
}

unsafe fn prepare(
    unit: u32,
    address: UW,
    send: *const UB,
    to_send: u32,
    receive: *mut UB,
    to_receive: u32,
) {
    let t = transfer(unit);
    store!(t.state = START);
    store!(t.address = address);
    store!(t.to_send = to_send);
    store!(t.to_receive = to_receive);
    store!(t.send = send);
    store!(t.receive = receive);
}

/// The C's result: the error, or the size less what was not sent.
unsafe fn result(unit: u32, err: ER, size: u32) -> i32 {
    if err < E_OK {
        return err;
    }
    let t = transfer(unit);
    size.wrapping_sub(load!(t.to_send)) as i32
}

pub unsafe fn read_from(unit: u32, address: UW, buf: *mut UB, size: u32) -> i32 {
    prepare(unit, address, core::ptr::null(), 0, buf, size);
    let err = run(unit);
    result(unit, err, size)
}

pub unsafe fn write_to(unit: u32, address: UW, buf: *const UB, size: u32) -> i32 {
    prepare(unit, address, buf, size, core::ptr::null_mut(), 0);
    let err = run(unit);
    result(unit, err, size)
}

pub unsafe fn execute(unit: u32, exec: &T_I2C_EXEC) -> i32 {
    prepare(
        unit,
        exec.sadr,
        exec.snd_data,
        exec.snd_size as u32,
        exec.rcv_data,
        exec.rcv_size as u32,
    );
    let err = run(unit);
    if err < E_OK {
        err
    } else {
        exec.snd_size + exec.rcv_size
    }
}

pub unsafe fn open(unit: u32) {
    let intno = INTERRUPT[unit as usize];
    EnableInt(intno, PRIORITY);
    EnableInt(intno + 1, PRIORITY);
}

pub unsafe fn close(unit: u32) {
    let intno = INTERRUPT[unit as usize];
    DisableInt(intno);
    DisableInt(intno + 1);
}

/// Clock the port, set its timing and define its interrupts.
pub unsafe fn init(unit: u32) -> ER {
    replace(RCC_CCIPR, CCIPR_I2C_SELECT, 0); // clocked by PCLK
    set(RCC_APB1ENR1, 0x0020_0000 << unit);

    write(register_of(unit, CR1), 0);
    write(register_of(unit, TIMINGR), TIMING);

    let intno = INTERRUPT[unit as usize];
    let err = define_interrupt(intno, on_event);
    if err < E_OK {
        return err;
    }
    define_interrupt(intno + 1, on_error)
}
