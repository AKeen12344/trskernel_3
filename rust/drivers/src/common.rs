//! What the sample drivers share: registering with mSDI, register access and
//! the kernel calls they make.

use core::ffi::c_void;
use core::ptr::{read_volatile, write_volatile};

use trs_types::{ER, ID, SZ, TDK_UNDEF, TMO, T_DINT, T_IDEV, UINT};

use crate::msdrvif::{msdi_def_dev, msdi_del_dev, CloseFn, IoFn, OpenFn, T_DMSDI, T_MSDI};

extern "C" {
    pub fn Kmalloc(size: SZ) -> *mut c_void;
    pub fn Kfree(memory: *mut c_void);
    pub fn EnableInt(intno: UINT, level: i32);
    pub fn DisableInt(intno: UINT);
    pub fn ClearInt(intno: UINT);
    pub fn tk_def_int(intno: UINT, dint: *const T_DINT) -> ER;
    pub fn tk_get_tid() -> ID;
    pub fn tk_slp_tsk(tmout: TMO) -> ER;
    pub fn tk_wup_tsk(tskid: ID) -> ER;
}

pub unsafe fn read(address: usize) -> u32 {
    read_volatile(address as *const u32)
}

pub unsafe fn write(address: usize, value: u32) {
    write_volatile(address as *mut u32, value);
}

/// Set bits of a register.
pub unsafe fn set(address: usize, bits: u32) {
    write(address, read(address) | bits);
}

/// Replace a field of a register.
pub unsafe fn replace(address: usize, mask: u32, value: u32) {
    write(address, (read(address) & !mask) | value);
}

/// An interrupt handler written in a high level language.
pub unsafe fn define_interrupt(intno: UINT, handler: unsafe extern "C" fn(UINT)) -> ER {
    let dint = T_DINT {
        intatr: trs_types::TA_HLNG,
        inthdr: core::mem::transmute::<*const (), trs_types::FP>(handler as *const ()),
    };
    tk_def_int(intno, &dint)
}

pub struct Functions {
    pub open: OpenFn,
    pub close: CloseFn,
    pub read: IoFn,
    pub write: IoFn,
}

unsafe extern "C" fn event(_evttyp: i32, _evtinf: *mut c_void, _msdi: *mut T_MSDI) -> i32 {
    trs_types::E_NOSPT
}

/// Register unit `unit` of a driver, named `name` with a letter for the unit.
/// `exinf` is its control block, freed if registration fails.
pub unsafe fn register(
    name: &[u8; 3],
    unit: u32,
    exinf: *mut c_void,
    functions: Functions,
) -> Result<(*mut T_MSDI, T_IDEV), ER> {
    let mut devnm = [0; trs_types::L_DEVNM + 1];
    devnm[..3].copy_from_slice(name);
    devnm[3] = b'a' + unit as u8;

    let dmsdi = T_DMSDI {
        exinf,
        devnm,
        drvatr: 0,
        devatr: TDK_UNDEF,
        nsub: 0,
        blksz: 1,
        openfn: Some(functions.open),
        closefn: Some(functions.close),
        readfn: Some(functions.read),
        writefn: Some(functions.write),
        eventfn: Some(event),
    };
    let mut idev = T_IDEV { evtmbfid: 0 };
    let mut msdi = core::ptr::null_mut();
    let err = msdi_def_dev(&dmsdi, &mut idev, &mut msdi);
    if err != trs_types::E_OK {
        Kfree(exinf);
        return Err(err);
    }
    Ok((msdi, idev))
}

/// Undo [`register`] after the hardware failed to start.
pub unsafe fn unregister(msdi: *mut T_MSDI, exinf: *mut c_void) {
    msdi_del_dev(msdi);
    Kfree(exinf);
}

/// The control block of a driver: allocated, and zeroed.
pub unsafe fn allocate<T>() -> *mut T {
    let p = Kmalloc(core::mem::size_of::<T>() as SZ).cast::<T>();
    if !p.is_null() {
        p.write_bytes(0, 1);
    }
    p
}
