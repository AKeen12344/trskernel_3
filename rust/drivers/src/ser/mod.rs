//! The serial driver (was `ser.c`). Data moves through two ring buffers, which
//! the interrupt handler fills and drains.

mod stm32l4;

use core::ptr::{addr_of_mut, read_volatile, write_volatile};
use core::sync::atomic::{AtomicPtr, Ordering};

use trs_kernel::cpu::interrupts_disabled;
use trs_types::{
    ER, E_BUSY, E_NOMEM, E_OACV, E_OK, E_PAR, ID, INT, TDN_EVENT, TD_READ, TD_WRITE, TMO, TMO_FEVR,
    T_DEVREQ, UB, UINT, UW, W,
};

use crate::common::*;
use crate::msdrvif::T_MSDI;

const UNITS: usize = 5;
const BUFFER_SIZE: u32 = 50;

// Attribute data numbers (`T_DN_SER_ATR`)
const TDN_SER_MODE: W = -100;
const TDN_SER_SPEED: W = -101;
const TDN_SER_SNDTMO: W = -102;
const TDN_SER_RCVTMO: W = -103;
const TDN_SER_COMERR: W = -104;
/// Write only: a value other than 0 sends a break
const TDN_SER_BREAK: W = -105;

/// The receive buffer overflowed
const ERR_OVERFLOW: UW = 1 << 7;

// Defaults: 8 bits, 1 stop bit, no parity, no flow control. `ser_cnf.h` asked
// for CTS and RTS but never got them, and the board has no pins set up for them
const DEFAULT_SPEED: UW = 115_200;
const DEFAULT_MODE: UW = 0;

/// A ring buffer shared with the interrupt handler.
#[repr(C)]
struct Buffer {
    top: u32,
    tail: u32,
    waiting: ID,
    data: [UB; BUFFER_SIZE as usize],
}

#[repr(C)]
struct Dcb {
    unit: u32,
    omode: UINT,
    evtmbfid: ID,
    mode: UW,
    speed: UW,
    error: UW,
    send_timeout: TMO,
    receive_timeout: TMO,
    interrupt: UINT,
    priority: i32,
    send: Buffer,
    receive: Buffer,
}

static DCB: [AtomicPtr<Dcb>; UNITS] = [const { AtomicPtr::new(core::ptr::null_mut()) }; UNITS];

fn dcb(unit: u32) -> *mut Dcb {
    DCB[unit as usize].load(Ordering::Relaxed)
}

/// The place after `index` in a buffer.
fn after(index: u32) -> u32 {
    let next = index.wrapping_add(1);
    if next >= BUFFER_SIZE {
        0
    } else {
        next
    }
}

unsafe fn top(b: *mut Buffer) -> u32 {
    read_volatile(addr_of_mut!((*b).top))
}

unsafe fn tail(b: *mut Buffer) -> u32 {
    read_volatile(addr_of_mut!((*b).tail))
}

unsafe fn put(b: *mut Buffer, at: u32, value: UB) {
    write_volatile(addr_of_mut!((*b).data).cast::<UB>().add(at as usize), value);
}

unsafe fn get(b: *mut Buffer, at: u32) -> UB {
    read_volatile(addr_of_mut!((*b).data).cast::<UB>().add(at as usize))
}

unsafe fn wake(b: *mut Buffer) {
    let waiting = read_volatile(addr_of_mut!((*b).waiting));
    if waiting != 0 {
        tk_wup_tsk(waiting);
        write_volatile(addr_of_mut!((*b).waiting), 0);
    }
}

// Called by the interrupt handler

/// Take the next byte to send, if there is one.
unsafe fn next_to_send(unit: u32) -> Option<UB> {
    let b = addr_of_mut!((*dcb(unit)).send);
    let at = tail(b);
    if top(b) == at {
        return None;
    }
    let value = get(b, at);
    write_volatile(addr_of_mut!((*b).tail), after(at));
    wake(b);
    Some(value)
}

/// Store a byte that arrived.
unsafe fn received(unit: u32, value: UB) {
    let b = addr_of_mut!((*dcb(unit)).receive);
    let at = top(b);
    let next = after(at);
    if next != tail(b) {
        put(b, at, value);
        write_volatile(addr_of_mut!((*b).top), next);
    } else {
        failed(unit, ERR_OVERFLOW);
    }
    wake(b);
}

/// Record a communication error.
unsafe fn failed(unit: u32, error: UW) {
    let p = addr_of_mut!((*dcb(unit)).error);
    write_volatile(p, read_volatile(p) | error);
}

// Attribute data

/// Set the size of an attribute in the request.
unsafe fn attribute_size(req: *mut T_DEVREQ) -> ER {
    (*req).asize = match (*req).start {
        TDN_EVENT | TDN_SER_MODE | TDN_SER_SPEED | TDN_SER_COMERR | TDN_SER_SNDTMO
        | TDN_SER_RCVTMO | TDN_SER_BREAK => 4,
        _ => return E_PAR,
    };
    E_OK
}

unsafe fn read_attribute(d: *mut Dcb, req: *mut T_DEVREQ) -> ER {
    let err = attribute_size(req);
    if err != E_OK || (*req).size == 0 {
        return err;
    }
    if (*req).start == TDN_SER_BREAK {
        return E_PAR;
    }
    let out = (*req).buf.cast::<u32>();
    *out = match (*req).start {
        TDN_EVENT => (*d).evtmbfid as u32,
        TDN_SER_MODE => (*d).mode,
        TDN_SER_SPEED => (*d).speed,
        TDN_SER_SNDTMO => (*d).send_timeout as u32,
        TDN_SER_RCVTMO => (*d).receive_timeout as u32,
        // Reading the errors clears them
        _ => interrupts_disabled(|| {
            let p = addr_of_mut!((*d).error);
            let error = read_volatile(p);
            write_volatile(p, 0);
            error
        }),
    };
    E_OK
}

unsafe fn write_attribute(d: *mut Dcb, req: *mut T_DEVREQ) -> ER {
    let err = attribute_size(req);
    if err != E_OK || (*req).size == 0 {
        return err;
    }
    let value = *(*req).buf.cast::<u32>();
    match (*req).start {
        TDN_EVENT => (*d).evtmbfid = value as ID,
        TDN_SER_MODE => {
            (*d).mode = value;
            stm32l4::set_mode((*d).unit, value);
        }
        TDN_SER_SPEED => {
            (*d).speed = value;
            stm32l4::set_speed((*d).unit, value);
        }
        TDN_SER_SNDTMO => (*d).send_timeout = value as TMO,
        TDN_SER_RCVTMO => (*d).receive_timeout = value as TMO,
        TDN_SER_BREAK => {
            if value != 0 {
                stm32l4::send_break((*d).unit);
            }
        }
        _ => return E_PAR,
    }
    E_OK
}

// Data

/// Receive until the request is full; with a size of 0, count what is waiting.
unsafe fn read_data(d: *mut Dcb, req: *mut T_DEVREQ) -> ER {
    let b = addr_of_mut!((*d).receive);
    let mut at = tail(b);
    let mut out = (*req).buf.cast::<UB>();
    let mut left = (*req).size;
    let mut err = E_OK;

    if left == 0 {
        let mut ready = top(b).wrapping_sub(tail(b)) as W;
        if ready < 0 {
            ready += BUFFER_SIZE as W;
        }
        (*req).asize = ready;
        return err;
    }
    while left != 0 {
        DisableInt((*d).interrupt);
        if top(b) != at {
            *out = get(b, at);
            out = out.add(1);
            at = after(at);
            write_volatile(addr_of_mut!((*b).tail), at);
            EnableInt((*d).interrupt, (*d).priority);
            left = left.wrapping_sub(1);
        } else {
            write_volatile(addr_of_mut!((*b).waiting), tk_get_tid());
            EnableInt((*d).interrupt, (*d).priority);
            err = tk_slp_tsk((*d).receive_timeout);
            if err != E_OK {
                break;
            }
        }
    }
    (*req).asize = (*req).size.wrapping_sub(left);
    err
}

/// Send all of the request; with a size of 0, count the room there is.
unsafe fn write_data(d: *mut Dcb, req: *mut T_DEVREQ) -> ER {
    let b = addr_of_mut!((*d).send);
    let mut data = (*req).buf.cast_const().cast::<UB>();
    let mut left = (*req).size;
    let mut err = E_OK;

    if left == 0 {
        DisableInt((*d).interrupt);
        let mut used = top(b).wrapping_sub(tail(b)) as W;
        EnableInt((*d).interrupt, (*d).priority);
        if used < 0 {
            used += BUFFER_SIZE as W;
        }
        // One place stays empty, to tell a full buffer from an empty one
        (*req).asize = BUFFER_SIZE as W - 1 - used;
        return err;
    }
    while left != 0 {
        let next = after(top(b));
        DisableInt((*d).interrupt);
        if next != tail(b) {
            // With nothing queued, try the hardware first
            let sent = top(b) == tail(b) && stm32l4::send((*d).unit, *data) != E_BUSY;
            if !sent {
                put(b, top(b), *data);
                write_volatile(addr_of_mut!((*b).top), next);
            }
            data = data.add(1);
            EnableInt((*d).interrupt, (*d).priority);
            left = left.wrapping_sub(1);
        } else {
            write_volatile(addr_of_mut!((*b).waiting), tk_get_tid());
            EnableInt((*d).interrupt, (*d).priority);
            err = tk_slp_tsk((*d).send_timeout);
            if err != E_OK {
                break;
            }
        }
    }
    (*req).asize = (*req).size.wrapping_sub(left);
    err
}

// Driver functions

unsafe fn control_block(msdi: *mut T_MSDI) -> *mut Dcb {
    (*msdi).dmsdi.exinf.cast()
}

unsafe extern "C" fn open(_devid: ID, omode: UINT, msdi: *mut T_MSDI) -> ER {
    let d = control_block(msdi);
    (*d).omode = omode;
    for b in [addr_of_mut!((*d).send), addr_of_mut!((*d).receive)] {
        (*b).top = 0;
        (*b).tail = 0;
        (*b).waiting = 0;
    }
    stm32l4::start((*d).unit);
    E_OK
}

unsafe extern "C" fn close(_devid: ID, _option: UINT, msdi: *mut T_MSDI) -> ER {
    stm32l4::stop((*control_block(msdi)).unit);
    E_OK
}

unsafe extern "C" fn read_request(req: *mut T_DEVREQ, msdi: *mut T_MSDI) -> INT {
    let d = control_block(msdi);
    if (*req).start < 0 {
        read_attribute(d, req)
    } else if (*d).omode & TD_READ != 0 {
        read_data(d, req)
    } else {
        E_OACV
    }
}

unsafe extern "C" fn write_request(req: *mut T_DEVREQ, msdi: *mut T_MSDI) -> INT {
    let d = control_block(msdi);
    if (*req).start < 0 {
        write_attribute(d, req)
    } else if (*d).omode & TD_WRITE != 0 {
        write_data(d, req)
    } else {
        E_OACV
    }
}

/// Register serial unit `unit` (0 is USART1) and set up its hardware.
#[no_mangle]
unsafe extern "C" fn dev_init_ser(unit: UW) -> ER {
    if unit as usize >= UNITS {
        return E_PAR;
    }
    let d = allocate::<Dcb>();
    if d.is_null() {
        return E_NOMEM;
    }
    DCB[unit as usize].store(d, Ordering::Relaxed);

    let functions = Functions {
        open,
        close,
        read: read_request,
        write: write_request,
    };
    let (msdi, idev) = match register(b"ser", unit, d.cast(), functions) {
        Ok(registered) => registered,
        Err(err) => return err,
    };
    (*d).unit = unit;
    (*d).evtmbfid = idev.evtmbfid;

    let (interrupt, priority, err) = stm32l4::init(unit);
    (*d).interrupt = interrupt;
    (*d).priority = priority;
    if err != E_OK {
        unregister(msdi, d.cast());
        return err;
    }

    (*d).speed = DEFAULT_SPEED;
    stm32l4::set_speed(unit, DEFAULT_SPEED);
    (*d).mode = DEFAULT_MODE;
    stm32l4::set_mode(unit, DEFAULT_MODE);
    (*d).send_timeout = TMO_FEVR;
    (*d).receive_timeout = TMO_FEVR;
    E_OK
}
