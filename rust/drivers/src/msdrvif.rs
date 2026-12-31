//! mSDI: a simple layer between the device manager and a driver (was
//! `msdrvif.c`). It serializes calls with a lock and needs no abort handling.

use core::ffi::c_void;

use trs_types::{
    FastLock, ATR, ER, E_NOMEM, E_NOSPT, E_OK, FP, ID, INT, L_DEVNM, TMO, T_DDEV, T_DEVREQ, T_IDEV,
    UB, UINT, W,
};

extern "C" {
    fn tk_def_dev(devnm: *const UB, ddev: *const T_DDEV, idev: *mut T_IDEV) -> ID;
    fn CreateLock(lock: *mut FastLock, name: *const UB) -> ER;
    fn DeleteLock(lock: *mut FastLock);
    fn Lock(lock: *mut FastLock);
    fn Unlock(lock: *mut FastLock);
    fn Kmalloc(size: trs_types::SZ) -> *mut c_void;
    fn Kfree(memory: *mut c_void);
}

/// `TDC_READ`
const READ: INT = 1;

pub type OpenFn = unsafe extern "C" fn(ID, UINT, *mut T_MSDI) -> ER;
pub type CloseFn = unsafe extern "C" fn(ID, UINT, *mut T_MSDI) -> ER;
pub type IoFn = unsafe extern "C" fn(*mut T_DEVREQ, *mut T_MSDI) -> INT;
pub type EventFn = unsafe extern "C" fn(INT, *mut c_void, *mut T_MSDI) -> INT;

/// What a driver registers. A missing function is null.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DMSDI {
    pub exinf: *mut c_void,
    pub devnm: [UB; L_DEVNM + 1],
    pub drvatr: ATR,
    pub devatr: ATR,
    pub nsub: INT,
    pub blksz: INT,
    pub openfn: Option<OpenFn>,
    pub closefn: Option<CloseFn>,
    pub readfn: Option<IoFn>,
    pub writefn: Option<IoFn>,
    pub eventfn: Option<EventFn>,
}

/// A registered device.
#[repr(C)]
pub struct T_MSDI {
    pub devid: ID,
    pub lock: FastLock,
    pub dmsdi: T_DMSDI,
}

/// Run a driver function with the device locked.
unsafe fn locked<R>(msdi: *mut T_MSDI, f: impl FnOnce() -> R) -> R {
    Lock(&raw mut (*msdi).lock);
    let result = f();
    Unlock(&raw mut (*msdi).lock);
    result
}

unsafe extern "C" fn open(devid: ID, omode: UINT, msdi: *mut T_MSDI) -> ER {
    match (*msdi).dmsdi.openfn {
        Some(f) => locked(msdi, || f(devid, omode, msdi)),
        None => E_OK,
    }
}

unsafe extern "C" fn close(devid: ID, option: UINT, msdi: *mut T_MSDI) -> ER {
    match (*msdi).dmsdi.closefn {
        Some(f) => locked(msdi, || f(devid, option, msdi)),
        None => E_OK,
    }
}

/// Carry out a request at once; the result is left in the request.
unsafe extern "C" fn execute(req: *mut T_DEVREQ, _tmout: TMO, msdi: *mut T_MSDI) -> ER {
    let d = &(*msdi).dmsdi;
    let f = if (*req).cmd() == READ {
        d.readfn
    } else {
        d.writefn
    };
    let Some(f) = f else {
        return E_NOSPT;
    };
    // Device specific data needs a block size
    if (*req).start >= 0 && d.blksz <= 0 {
        return E_NOSPT;
    }
    (*req).error = locked(msdi, || f(req, msdi));
    E_OK
}

/// Every request is finished by the time it is waited for.
unsafe extern "C" fn wait(_req: *mut T_DEVREQ, _nreq: INT, _tmout: TMO, _msdi: *mut T_MSDI) -> INT {
    0
}

unsafe extern "C" fn abort(_tskid: ID, _req: *mut T_DEVREQ, _nreq: INT, _msdi: *mut T_MSDI) -> ER {
    E_OK
}

unsafe extern "C" fn event(evttyp: INT, evtinf: *mut c_void, msdi: *mut T_MSDI) -> INT {
    match (*msdi).dmsdi.eventfn {
        Some(f) => locked(msdi, || f(evttyp, evtinf, msdi)),
        None => E_OK,
    }
}

/// A function as the device manager takes it, which calls it by its real type.
fn erase(f: *const ()) -> FP {
    // SAFETY: both are pointer sized, and a null pointer is `None`
    unsafe { core::mem::transmute::<*const (), FP>(f) }
}

/// Register a device. `p_msdi`, if given, receives its control block.
///
/// # Safety
/// `dmsdi` and `idev` must be valid, and `p_msdi` valid or null.
#[no_mangle]
pub unsafe extern "C" fn msdi_def_dev(
    dmsdi: *const T_DMSDI,
    idev: *mut T_IDEV,
    p_msdi: *mut *mut T_MSDI,
) -> ER {
    let msdi = Kmalloc(core::mem::size_of::<T_MSDI>() as _).cast::<T_MSDI>();
    if msdi.is_null() {
        return E_NOMEM;
    }
    (&raw mut (*msdi).dmsdi).write(*dmsdi);

    // As in the C, the lock keeps the caller's copy of the name, which nothing
    // reads
    let err = CreateLock(&raw mut (*msdi).lock, (*dmsdi).devnm.as_ptr());
    if err < E_OK {
        Kfree(msdi.cast());
        return err;
    }

    let ddev = T_DDEV {
        exinf: msdi.cast(),
        drvatr: (*dmsdi).drvatr,
        devatr: (*dmsdi).devatr,
        nsub: (*dmsdi).nsub,
        blksz: (*dmsdi).blksz as W,
        openfn: erase(open as *const ()),
        closefn: erase(close as *const ()),
        execfn: erase(execute as *const ()),
        waitfn: erase(wait as *const ()),
        abortfn: erase(abort as *const ()),
        eventfn: erase(event as *const ()),
    };
    let devid = tk_def_dev((*msdi).dmsdi.devnm.as_ptr(), &ddev, idev);
    if devid < E_OK {
        DeleteLock(&raw mut (*msdi).lock);
        Kfree(msdi.cast());
        return devid;
    }

    (*msdi).devid = devid;
    if !p_msdi.is_null() {
        *p_msdi = msdi;
    }
    E_OK
}

/// Delete a registered device.
///
/// # Safety
/// `msdi` must be a control block from [`msdi_def_dev`].
#[no_mangle]
pub unsafe extern "C" fn msdi_del_dev(msdi: *mut T_MSDI) -> ER {
    // Deleting returns the device ID
    let err = tk_def_dev(
        (*msdi).dmsdi.devnm.as_ptr(),
        core::ptr::null(),
        core::ptr::null_mut(),
    );
    if err <= E_OK {
        return err;
    }
    DeleteLock(&raw mut (*msdi).lock);
    Kfree(msdi.cast());
    E_OK
}
