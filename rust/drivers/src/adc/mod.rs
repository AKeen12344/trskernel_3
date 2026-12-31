//! The A/D converter driver (was `adc.c`). A read starts at the channel in
//! `start` and converts `size` channels, one `UW` each.

mod stm32l4;

use trs_types::{
    ER, E_IO, E_NOMEM, E_OACV, E_OK, E_PAR, ID, INT, TDN_EVENT, TD_READ, T_DEVREQ, UINT, UW,
};

use crate::common::*;
use crate::msdrvif::T_MSDI;

const UNITS: u32 = 3;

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

unsafe fn read_data(d: *mut Dcb, req: *mut T_DEVREQ) -> ER {
    let size = (*req).size;
    let channel = (*req).start;
    if size == 0 {
        (*req).asize = stm32l4::channels_from(channel as UW);
        return E_OK;
    }
    let result = stm32l4::convert((*d).unit, channel, size, (*req).buf.cast());
    if result <= 0 {
        return result;
    }
    (*req).asize = result;
    if size == result {
        E_OK
    } else {
        E_IO
    }
}

unsafe fn control_block(msdi: *mut T_MSDI) -> *mut Dcb {
    (*msdi).dmsdi.exinf.cast()
}

unsafe extern "C" fn open(_devid: ID, omode: UINT, msdi: *mut T_MSDI) -> ER {
    let d = control_block(msdi);
    (*d).omode = omode;
    stm32l4::open((*d).unit)
}

unsafe extern "C" fn close(_devid: ID, _option: UINT, msdi: *mut T_MSDI) -> ER {
    stm32l4::close((*control_block(msdi)).unit);
    E_OK
}

unsafe extern "C" fn read_request(req: *mut T_DEVREQ, msdi: *mut T_MSDI) -> INT {
    let d = control_block(msdi);
    match (*req).start {
        0.. if (*d).omode & TD_READ != 0 => read_data(d, req),
        0.. => E_OACV,
        TDN_EVENT => event_buffer(d, req, false),
        _ => E_PAR,
    }
}

unsafe extern "C" fn write_request(req: *mut T_DEVREQ, msdi: *mut T_MSDI) -> INT {
    match (*req).start {
        TDN_EVENT => event_buffer(control_block(msdi), req, true),
        _ => E_PAR,
    }
}

/// Register converter `unit` (0 is ADC1) and set up its hardware.
#[no_mangle]
unsafe extern "C" fn dev_init_adc(unit: UW) -> ER {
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
    let (msdi, idev) = match register(b"adc", unit, d.cast(), functions) {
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
