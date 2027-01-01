//! Safe building blocks for the system calls. The raw pointers of the shared
//! kernel structures stay in here, so that a module built on this can be
//! written in safe Rust, apart from what its C interface hands it.
//!
//! There is one processor, so shared data is safe to use with interrupts
//! disabled. A [`Cs`] is the proof of that. Control blocks are only ever
//! reached through `&T`, and change through `Cell`.

#![deny(unsafe_op_in_unsafe_fn)]
// Which parts are used depends on the configuration
#![allow(dead_code)]

use core::cell::{Cell, UnsafeCell};
use core::marker::PhantomData;

use trs_types::{ER, E_LIMIT, E_NOEXS, E_OK, GCB, ID, INT, QUEUE, TCB, TMO, WINFO, WSPEC};

use crate::cpu;
use crate::object::Table;
use crate::task::knl_ctxtsk;
use crate::wait;

/// Interrupts are disabled for as long as a borrow of this lasts.
pub(crate) struct Cs(PhantomData<*mut ()>);

impl Cs {
    /// # Safety
    /// Interrupts are disabled, and stay so while the value is used.
    pub unsafe fn assume() -> Self {
        Cs(PhantomData)
    }
}

/// Run `f` with interrupts disabled, then switch tasks if it made another task
/// the one to run.
pub(crate) fn critical_section<R>(f: impl FnOnce(&Cs) -> R) -> R {
    // SAFETY: kernel code, so privileged, and `f` runs with interrupts off
    unsafe { cpu::critical_section(|| f(&Cs::assume())) }
}

/// Run `f` with interrupts disabled, without switching tasks.
pub(crate) fn locked<R>(f: impl FnOnce(&Cs) -> R) -> R {
    // SAFETY: as in `critical_section`
    unsafe { cpu::interrupts_disabled(|| f(&Cs::assume())) }
}

/// The queue of the tasks that wait for an object.
#[repr(transparent)]
pub struct WaitQueue(UnsafeCell<QUEUE>);

impl WaitQueue {
    pub(crate) fn head(&self) -> *mut QUEUE {
        self.0.get()
    }

    /// The ID of the first waiting task, or 0.
    pub(crate) fn first_id(&self, _cs: &Cs) -> ID {
        // SAFETY: the queue holds valid tasks, and cannot change under `_cs`
        unsafe { wait::knl_wait_tskid(self.head()) }
    }
}

/// A control block that a [`Table`] holds.
///
/// # Safety
/// The type is `repr(C)`, starts with the fields of a `GCB`, is valid when
/// zeroed, and all that changes in it is inside a `Cell` or a [`WaitQueue`].
pub unsafe trait ControlBlock {
    fn id(&self) -> &Cell<ID>;
    fn wait_queue(&self) -> &WaitQueue;
}

fn gcb<T: ControlBlock>(block: &T) -> *mut GCB {
    core::ptr::from_ref(block).cast_mut().cast()
}

impl<T: ControlBlock, const N: usize> Table<T, N> {
    /// The block of the object with this ID, if it exists.
    pub(crate) fn find<'cs>(&'static self, _cs: &'cs Cs, id: ID) -> Result<&'cs T, ER> {
        if !(1..=N as ID).contains(&id) {
            return Err(E_NOEXS);
        }
        // SAFETY: in range; a block is valid from the start and only shared
        let block: &T = unsafe { &*self.get(id) };
        if block.id().get() == 0 {
            return Err(E_NOEXS);
        }
        Ok(block)
    }

    /// Take a free block, with its ID set and nothing waiting for it.
    pub(crate) fn create<'cs>(&'static self, _cs: &'cs Cs) -> Result<(&'cs T, ID), ER> {
        // SAFETY: interrupts are off, and the table was set up at start-up
        let (block, id) = unsafe { self.allocate() }.ok_or(E_LIMIT)?;
        // SAFETY: as in `find`
        Ok((unsafe { &*block }, id))
    }

    /// Delete an object: its waiters get `E_DLT`.
    pub(crate) fn destroy(&'static self, _cs: &Cs, block: &T) {
        // SAFETY: only this table's blocks have this type, and what `delete`
        // writes is in a `Cell` or the queue
        unsafe { self.delete(core::ptr::from_ref(block).cast_mut()) }
    }
}

/// Would the calling task be at the head of the queue, if it joined it?
pub(crate) fn would_be_first<T: ControlBlock>(_cs: &Cs, block: &T) -> bool {
    // SAFETY: a task is running, and the block starts as a `GCB`
    unsafe {
        let tcb = *knl_ctxtsk.get();
        wait::knl_gcb_top_of_wait_queue(gcb(block), tcb) == tcb
    }
}

/// Release semaphore waiters, in queue order, for as long as `count` lasts.
/// With `overtake`, one that wants more than there is does not stop those
/// behind it.
///
/// Every task on `queue` must be waiting for a semaphore.
pub(crate) fn serve_counts(_cs: &Cs, queue: &WaitQueue, count: &Cell<INT>, overtake: bool) {
    let head = queue.head();
    // SAFETY: the queue holds valid tasks and cannot change under `_cs`, and
    // the next link is read before a task is taken off
    unsafe {
        let mut q = (*head).next;
        while q != head {
            let tcb: *mut TCB = q.cast();
            q = (*q).next;
            let wanted = (*tcb).winfo.sem.cnt;
            if count.get() < wanted {
                if overtake {
                    continue;
                }
                break;
            }
            wait::knl_wait_release_ok(tcb);
            count.set(count.get() - wanted);
            if count.get() <= 0 {
                break;
            }
        }
    }
}

/// What a task that has to wait waits for.
pub(crate) struct Wait<'a, T> {
    pub block: &'a T,
    pub spec: &'static WSPEC,
    pub info: WINFO,
}

/// Run `f` in a critical section. If it returns a [`Wait`], the calling task
/// waits until it is released or `tmout` passes; the result says which.
///
/// The caller has checked that it is a task that may wait.
pub(crate) fn wait_on<T: ControlBlock + 'static>(
    tmout: TMO,
    f: impl for<'cs> FnOnce(&'cs Cs) -> Result<Option<Wait<'cs, T>>, ER>,
) -> Result<ER, ER> {
    // Whoever ends the wait writes the result here, through the TCB. This
    // frame lasts until then
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    critical_section(|cs| {
        if let Some(request) = f(cs)? {
            // SAFETY: a task is running, and interrupts are off
            unsafe {
                let tcb = *knl_ctxtsk.get();
                (*tcb).wspec = request.spec;
                (*tcb).wercd = wercd;
                (*tcb).winfo = request.info;
                wait::knl_gcb_make_wait(gcb(request.block), tmout);
            }
        }
        Ok::<_, ER>(())
    })?;
    // SAFETY: a local, written through a pointer
    Ok(unsafe { wercd.read_volatile() })
}
