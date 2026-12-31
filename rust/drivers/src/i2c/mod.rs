//! The I2C driver (was `i2c.c`).

mod stm32l4;

use core::ffi::c_void;

use trs_types::{ER, E_NOMEM, E_OK, E_PAR, ID, INT, SZ, TDN_EVENT, T_DEVREQ, UB, UINT, UW, W};

use crate::common::*;
use crate::msdrvif::T_MSDI;

const UNITS: u32 = 3;
const MAX_SEND: SZ = 100;
const MAX_RECEIVE: SZ = 100;

/// Attribute data number of a combined send and receive
const TDN_I2C_EXEC: W = -100;

extern "C" {
    fn tk_swri_dev(dd: ID, start: W, buf: *const c_void, size: SZ, asize: *mut SZ) -> ER;
}

/// The data of `TDN_I2C_EXEC`.
#[repr(C)]
pub struct T_I2C_EXEC {
    pub sadr: UW,
    pub snd_size: SZ,
    pub snd_data: *mut UB,
    pub rcv_size: SZ,
    pub rcv_data: *mut UB,
}

const EXEC_SIZE: SZ = core::mem::size_of::<T_I2C_EXEC>() as SZ;

#[repr(C)]
struct Dcb {
    unit: u32,
    omode: UINT,
    evtmbfid: ID,
}

/// Read or write the ID of the event message buffer.
unsafe fn event_buffer(d: *mut Dcb, req: *mut T_DEVREQ, write: bool) -> ER {
    let size = (*req).size;
    // As the C compared it, without a sign
    if size as u32 >= 4 {
        let id = (*req).buf.cast::<ID>();
        if write {
            (*d).evtmbfid = *id;
        } else {
            *id = (*d).evtmbfid;
        }
    } else if size != 0 {
        return E_PAR;
    }
    (*req).asize = 4;
    E_OK
}

unsafe fn execute(d: *mut Dcb, req: *mut T_DEVREQ) -> ER {
    if (*req).size as u32 >= EXEC_SIZE as u32 {
        let exec = &*(*req).buf.cast::<T_I2C_EXEC>();
        if exec.snd_size <= 0 || exec.snd_size > MAX_SEND {
            return E_PAR;
        }
        if exec.rcv_size <= 0 || exec.rcv_size > MAX_RECEIVE {
            return E_PAR;
        }
        let result = stm32l4::execute((*d).unit, exec);
        if result <= 0 {
            return result;
        }
    } else if (*req).size != 0 {
        return E_PAR;
    }
    (*req).asize = EXEC_SIZE;
    E_OK
}

/// Read from or write to the device at the address in `start`.
unsafe fn data(d: *mut Dcb, req: *mut T_DEVREQ, write: bool) -> ER {
    let size = (*req).size;
    let most = if write { MAX_SEND } else { MAX_RECEIVE };
    if size <= 0 || size > most {
        return E_PAR;
    }
    let address = (*req).start as UW;
    let buf = (*req).buf.cast::<UB>();
    let result = if write {
        stm32l4::write_to((*d).unit, address, buf, size as u32)
    } else {
        stm32l4::read_from((*d).unit, address, buf, size as u32)
    };
    if result <= 0 {
        return result;
    }
    (*req).asize = result;
    E_OK
}

unsafe fn control_block(msdi: *mut T_MSDI) -> *mut Dcb {
    (*msdi).dmsdi.exinf.cast()
}

unsafe extern "C" fn open(_devid: ID, omode: UINT, msdi: *mut T_MSDI) -> ER {
    let d = control_block(msdi);
    (*d).omode = omode;
    stm32l4::open((*d).unit);
    E_OK
}

unsafe extern "C" fn close(_devid: ID, _option: UINT, msdi: *mut T_MSDI) -> ER {
    stm32l4::close((*control_block(msdi)).unit);
    E_OK
}

unsafe extern "C" fn read_request(req: *mut T_DEVREQ, msdi: *mut T_MSDI) -> INT {
    let d = control_block(msdi);
    match (*req).start {
        0.. => data(d, req, false),
        TDN_EVENT => event_buffer(d, req, false),
        _ => E_PAR,
    }
}

unsafe extern "C" fn write_request(req: *mut T_DEVREQ, msdi: *mut T_MSDI) -> INT {
    let d = control_block(msdi);
    match (*req).start {
        0.. => data(d, req, true),
        TDN_EVENT => event_buffer(d, req, true),
        TDN_I2C_EXEC => execute(d, req),
        _ => E_PAR,
    }
}

/// Register I2C unit `unit` (0 is I2C1) and set up its hardware.
#[no_mangle]
unsafe extern "C" fn dev_init_i2c(unit: UW) -> ER {
    if unit >= UNITS {
        return E_PAR;
    }
    let d = allocate::<Dcb>();
    if d.is_null() {
        return E_NOMEM;
    }
    let functions = Functions {
        open,
        close,
        read: read_request,
        write: write_request,
    };
    let (msdi, idev) = match register(b"iic", unit, d.cast(), functions) {
        Ok(registered) => registered,
        Err(err) => return err,
    };
    (*d).unit = unit;
    (*d).evtmbfid = idev.evtmbfid;

    let err = stm32l4::init(unit);
    if err != E_OK {
        unregister(msdi, d.cast());
    }
    err
}

/// Read register `radr` of the device at `sadr`.
#[no_mangle]
unsafe extern "C" fn i2c_read_reg(dd: ID, sadr: UW, radr: UW, value: *mut UB) -> ER {
    let mut register = radr;
    let exec = T_I2C_EXEC {
        sadr,
        snd_size: 1,
        snd_data: (&raw mut register).cast(),
        rcv_size: 1,
        rcv_data: value,
    };
    let mut asize = 0;
    tk_swri_dev(
        dd,
        TDN_I2C_EXEC,
        (&raw const exec).cast(),
        EXEC_SIZE,
        &mut asize,
    )
}

/// Write register `radr` of the device at `sadr`.
#[no_mangle]
unsafe extern "C" fn i2c_write_reg(dd: ID, sadr: UW, radr: UW, value: UB) -> ER {
    let data = [radr as UB, value];
    let mut asize = 0;
    tk_swri_dev(dd, sadr as W, data.as_ptr().cast(), 2, &mut asize)
}
