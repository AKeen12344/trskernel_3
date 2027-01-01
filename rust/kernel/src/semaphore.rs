//! Semaphores (was `kernel/tkernel/semaphore.c`). Built on [`crate::safe`]:
//! what is `unsafe` here is only what the C interface hands over.

#![deny(unsafe_op_in_unsafe_fn)]
// The C names, which C code uses
#![allow(non_upper_case_globals)]

use core::cell::Cell;
use core::ffi::c_void;
use trs_types::{
    ATR, CNF_MAX_SEMID, ER, E_OK, E_PAR, E_QOVR, ID, INT, TA_CNT, TA_TPRI, TCB, TMO, TTW_SEM,
    T_CSEM, WINFO, WINFO_SEM, WSPEC,
};

use crate::check;
use crate::object::{assert_gcb_head, Table};
use crate::safe::{
    critical_section, serve_counts, wait_on, would_be_first, ControlBlock, Cs, Wait, WaitQueue,
};
use crate::wait::knl_gcb_change_priority;

const NUM_SEMID: usize = CNF_MAX_SEMID as usize;

/// Semaphore control block. It starts as a `GCB` does, for the common wait
/// routines.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct SEMCB {
    wait_queue: WaitQueue,
    /// 0 while the control block is free
    semid: Cell<ID>,
    exinf: Cell<*mut c_void>,
    sematr: Cell<ATR>,
    semcnt: Cell<INT>,
    maxsem: Cell<INT>,
    #[cfg(use_object_name)]
    name: Cell<[u8; trs_types::OBJECT_NAME_LENGTH as usize]>,
}

assert_gcb_head!(SEMCB, semid, sematr);

// SAFETY: as `ControlBlock` asks; the assertion above checks the `GCB` fields
unsafe impl ControlBlock for SEMCB {
    fn id(&self) -> &Cell<ID> {
        &self.semid
    }

    fn wait_queue(&self) -> &WaitQueue {
        &self.wait_queue
    }
}

static SEMAPHORES: Table<SEMCB, NUM_SEMID> = Table::new();

/// # Safety
/// Called once, at start-up.
#[no_mangle]
pub unsafe extern "C" fn knl_semaphore_initialize() -> ER {
    // SAFETY: there are no tasks yet
    unsafe { SEMAPHORES.initialize() }
}

/// # Safety
/// `pk_csem` points to a creation packet.
#[no_mangle]
pub unsafe extern "C" fn tk_cre_sem(pk_csem: *const T_CSEM) -> ID {
    // SAFETY: the caller's pointer
    check::code(create(unsafe { &*pk_csem }))
}

fn create(packet: &T_CSEM) -> Result<ID, ER> {
    let mut valid = TA_TPRI | TA_CNT;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.sematr, valid)?;
    check::par(packet.isemcnt >= 0)?;
    check::par(packet.maxsem > 0)?;
    check::par(packet.maxsem >= packet.isemcnt)?;

    critical_section(|cs| {
        let (cb, semid) = SEMAPHORES.create(cs)?;
        cb.exinf.set(packet.exinf);
        cb.sematr.set(packet.sematr);
        cb.semcnt.set(packet.isemcnt);
        cb.maxsem.set(packet.maxsem);
        #[cfg(use_object_name)]
        if packet.sematr & trs_types::TA_DSNAME != 0 {
            // SAFETY: both names have this length
            unsafe {
                crate::tstdlib::knl_strncpy(
                    cb.name.as_ptr().cast(),
                    (&raw const packet.dsname).cast(),
                    trs_types::OBJECT_NAME_LENGTH,
                );
            }
        }
        Ok(semid)
    })
}

#[cfg(use_func_tk_del_sem)]
#[no_mangle]
pub extern "C" fn tk_del_sem(semid: ID) -> ER {
    check::code(delete(semid))
}

#[cfg(use_func_tk_del_sem)]
fn delete(semid: ID) -> Result<ER, ER> {
    check::id(semid, CNF_MAX_SEMID)?;
    critical_section(|cs| {
        SEMAPHORES.destroy(cs, SEMAPHORES.find(cs, semid)?);
        Ok(E_OK)
    })
}

#[no_mangle]
pub extern "C" fn tk_sig_sem(semid: ID, cnt: INT) -> ER {
    check::code(signal(semid, cnt))
}

fn signal(semid: ID, cnt: INT) -> Result<ER, ER> {
    check::id(semid, CNF_MAX_SEMID)?;
    check::par(cnt > 0)?;
    critical_section(|cs| {
        let cb = SEMAPHORES.find(cs, semid)?;
        if cnt > cb.maxsem.get().wrapping_sub(cb.semcnt.get()) {
            return Err(E_QOVR);
        }
        cb.semcnt.set(cb.semcnt.get().wrapping_add(cnt));
        serve(cs, cb);
        Ok(E_OK)
    })
}

/// Release the waiters that can now be satisfied.
fn serve(cs: &Cs, cb: &SEMCB) {
    // Without TA_CNT, nobody overtakes the first waiter
    let overtake = cb.sematr.get() & TA_CNT != 0;
    serve_counts(cs, &cb.wait_queue, &cb.semcnt, overtake);
}

/// A waiter's priority changed (`oldpri >= 0`) or a waiter left.
///
/// # Safety
/// The wait hooks call this, with interrupts disabled, for a task that waits
/// or waited for a semaphore.
unsafe fn reallocate(tcb: *mut TCB, oldpri: INT) {
    // SAFETY: as above
    let (cs, semid) = unsafe { (Cs::assume(), (*tcb).wid) };
    let Ok(cb) = SEMAPHORES.find(&cs, semid) else {
        return;
    };
    if oldpri >= 0 {
        // SAFETY: the task is on this semaphore's queue
        unsafe { knl_gcb_change_priority(core::ptr::from_ref(cb).cast_mut().cast(), tcb) };
    }
    // With TA_CNT every waiter has been looked at already
    if cb.sematr.get() & TA_CNT == 0 {
        serve(&cs, cb);
    }
}

unsafe extern "C" fn priority_changed(tcb: *mut TCB, oldpri: INT) {
    // SAFETY: a wait hook
    unsafe { reallocate(tcb, oldpri) };
}

unsafe extern "C" fn wait_released(tcb: *mut TCB) {
    // SAFETY: a wait hook
    unsafe { reallocate(tcb, -1) };
}

static WAIT_FIFO: WSPEC = WSPEC {
    tskwait: TTW_SEM,
    chg_pri_hook: None,
    rel_wai_hook: Some(wait_released),
};
static WAIT_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_SEM,
    chg_pri_hook: Some(priority_changed),
    rel_wai_hook: Some(wait_released),
};

#[no_mangle]
pub extern "C" fn tk_wai_sem(semid: ID, cnt: INT, tmout: TMO) -> ER {
    check::code(acquire(semid, cnt, tmout))
}

fn acquire(semid: ID, cnt: INT, tmout: TMO) -> Result<ER, ER> {
    check::id(semid, CNF_MAX_SEMID)?;
    check::par(cnt > 0)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    wait_on(tmout, |cs| {
        let cb = SEMAPHORES.find(cs, semid)?;
        if cfg!(chk_par) && cnt > cb.maxsem.get() {
            return Err(E_PAR);
        }
        let first = cb.sematr.get() & TA_CNT != 0 || would_be_first(cs, cb);
        if first && cb.semcnt.get() >= cnt {
            cb.semcnt.set(cb.semcnt.get() - cnt);
            return Ok(None);
        }
        Ok(Some(Wait {
            block: cb,
            spec: if cb.sematr.get() & TA_TPRI != 0 {
                &WAIT_BY_PRIORITY
            } else {
                &WAIT_FIFO
            },
            info: WINFO {
                sem: WINFO_SEM { cnt },
            },
        }))
    })
}

/// # Safety
/// `pk_rsem` points to room for the answer.
#[cfg(use_func_tk_ref_sem)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_sem(semid: ID, pk_rsem: *mut trs_types::T_RSEM) -> ER {
    check::code(refer(semid).map(|answer| {
        // SAFETY: the caller's pointer
        unsafe { pk_rsem.write(answer) };
        E_OK
    }))
}

#[cfg(use_func_tk_ref_sem)]
fn refer(semid: ID) -> Result<trs_types::T_RSEM, ER> {
    check::id(semid, CNF_MAX_SEMID)?;
    critical_section(|cs| {
        let cb = SEMAPHORES.find(cs, semid)?;
        Ok(trs_types::T_RSEM {
            exinf: cb.exinf.get(),
            wtsk: cb.wait_queue.first_id(cs),
            semcnt: cb.semcnt.get(),
        })
    })
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    use crate::safe::locked;

    /// # Safety
    /// `name` points to room for a pointer.
    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_semaphore_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_SEMID).and_then(|()| {
            locked(|cs| {
                let cb = SEMAPHORES.find(cs, id)?;
                if cb.sematr.get() & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                // SAFETY: the caller's pointer
                unsafe { *name = cb.name.as_ptr().cast() };
                Ok(E_OK)
            })
        }))
    }

    /// The IDs of the semaphores that exist.
    ///
    /// # Safety
    /// `list` has room for `nent` IDs.
    #[cfg(use_func_td_lst_sem)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_sem(list: *mut ID, nent: INT) -> INT {
        // SAFETY: interrupts are off, and the caller's pointer
        locked(|_| unsafe { SEMAPHORES.list(list, nent) })
    }

    /// # Safety
    /// `pk_rsem` points to room for the answer.
    #[cfg(use_func_td_ref_sem)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_sem(semid: ID, pk_rsem: *mut trs_types::TD_RSEM) -> ER {
        check::code(check::id(semid, CNF_MAX_SEMID).and_then(|()| {
            locked(|cs| {
                let cb = SEMAPHORES.find(cs, semid)?;
                let answer = trs_types::TD_RSEM {
                    exinf: cb.exinf.get(),
                    wtsk: cb.wait_queue.first_id(cs),
                    semcnt: cb.semcnt.get(),
                };
                // SAFETY: the caller's pointer
                unsafe { pk_rsem.write(answer) };
                Ok(E_OK)
            })
        }))
    }

    /// The IDs of the tasks waiting for a semaphore, in queue order.
    ///
    /// # Safety
    /// `list` has room for `nent` IDs.
    #[cfg(use_func_td_sem_que)]
    #[no_mangle]
    unsafe extern "C" fn td_sem_que(semid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(semid, CNF_MAX_SEMID).and_then(|()| {
            locked(|cs| {
                let cb = SEMAPHORES.find(cs, semid)?;
                // SAFETY: interrupts are off, and the caller's pointer
                Ok(unsafe { crate::object::list_waiters(cb.wait_queue.head(), list, nent) })
            })
        }))
    }
}
