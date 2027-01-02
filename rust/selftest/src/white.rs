//! Internal paths, and states that should be impossible.

use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};

use trs_types::*;

use super::*;

static mut LOCK: OBJLOCK = OBJLOCK {
    wtskq: QUEUE {
        next: null_mut(),
        prev: null_mut(),
    },
};
/// What a sleeping task was woken with.
static GOT: AtomicI32 = AtomicI32::new(0);

extern "C" {
    static mut knl_ctxtsk: *mut TCB;
    static mut knl_schedtsk: *mut TCB;
    static mut knl_tcb_table: [TCB; CNF_MAX_TSKID as usize];
    fn knl_LockOBJ(lock: *mut OBJLOCK);
    fn knl_UnlockOBJ(lock: *mut OBJLOCK);
    fn knl_make_wait(tmout: TMO, atr: ATR);
    fn knl_make_wait_reltim(tmout: RELTIM, atr: ATR);
    fn knl_wait_release_ok_ercd(tcb: *mut TCB, ercd: ER);
    fn knl_dispatch();
    fn disint() -> UINT;
    #[cfg(target_arch = "arm")]
    fn set_basepri(state: UINT);
    #[cfg(target_arch = "riscv32")]
    fn knl_rv_restore(state: UINT);
    fn tk_ext_tsk();
    fn tk_slp_tsk(tmout: TMO) -> ER;
    fn tk_dly_tsk(time: RELTIM) -> ER;
    fn tk_sta_tsk(tskid: ID, stacd: INT) -> ER;
    fn tk_ter_tsk(tskid: ID) -> ER;
    fn tk_del_tsk(tskid: ID) -> ER;
    fn tk_rel_wai(tskid: ID) -> ER;
    fn tk_sus_tsk(tskid: ID) -> ER;
    fn tk_rsm_tsk(tskid: ID) -> ER;
    fn tk_frsm_tsk(tskid: ID) -> ER;
    fn tk_wup_tsk(tskid: ID) -> ER;
    fn tk_chg_pri(tskid: ID, tskpri: PRI) -> ER;
}

unsafe fn restore(state: UINT) {
    #[cfg(target_arch = "arm")]
    set_basepri(state);
    #[cfg(target_arch = "riscv32")]
    knl_rv_restore(state);
}

/// `DI` ... `EI`
unsafe fn interrupts_disabled(f: impl FnOnce()) {
    let state = disint();
    f();
    restore(state);
}

/// `BEGIN_CRITICAL_SECTION` ... `END_CRITICAL_SECTION`, from a task.
unsafe fn critical_section(f: impl FnOnce()) {
    interrupts_disabled(|| {
        f();
        if knl_ctxtsk != knl_schedtsk {
            knl_dispatch();
        }
    });
}

unsafe fn tcb(tskid: ID) -> *mut TCB {
    core::ptr::addr_of_mut!(knl_tcb_table)
        .cast::<TCB>()
        .add(tskid as usize - 1)
}

unsafe fn lock() -> *mut OBJLOCK {
    addr_of_mut!(LOCK)
}

unsafe fn init_lock() {
    (*lock()).wtskq.next = null_mut();
}

#[cfg(use_imalloc)]
unsafe extern "C" fn internal_allocator() {
    extern "C" {
        fn knl_Imalloc(size: SZ) -> *mut c_void;
        fn knl_Icalloc(nmemb: SZ, size: SZ) -> *mut c_void;
        fn knl_Irealloc(memory: *mut c_void, size: SZ) -> *mut c_void;
        fn knl_Ifree(memory: *mut c_void);
    }

    check!(knl_Imalloc(0).is_null());
    check!(knl_Imalloc(INT::MAX as SZ).is_null()); // cannot be rounded up
    check!(knl_Icalloc(0x10000, 0x10000).is_null()); // size overflows
    let p = knl_Imalloc(1);
    check!(!p.is_null());
    knl_Ifree(p);

    let p = knl_Icalloc(8, 4).cast::<u8>();
    check!(!p.is_null());
    for i in 0..32 {
        eq!(p.add(i).read_volatile(), 0);
    }
    check!(knl_Icalloc(1, 0x10_0000).is_null());

    for i in 0..32 {
        p.add(i).write_volatile(i as u8);
    }
    let q = knl_Irealloc(p.cast(), 64).cast::<u8>();
    check!(!q.is_null());
    for i in 0..32 {
        eq!(q.add(i).read_volatile(), i);
    }
    let q = knl_Irealloc(q.cast(), 16).cast::<u8>();
    check!(!q.is_null());
    eq!(q.add(15).read_volatile(), 15);
    check!(knl_Irealloc(q.cast(), 0x10_0000).is_null()); // q stays valid
    check!(knl_Irealloc(q.cast(), 0).is_null()); // frees q
    let p = knl_Irealloc(null_mut(), 8);
    check!(!p.is_null());
    knl_Ifree(p);
}

unsafe extern "C" fn contender(_: INT, _: *mut c_void) {
    knl_LockOBJ(lock());
    trace(b'c' as _);
    knl_UnlockOBJ(lock());
    tk_ext_tsk();
}

unsafe extern "C" fn object_lock_contention() {
    init_lock();
    knl_LockOBJ(lock());
    let t = spawn(contender, HIGH_PRI, 0);
    trace_was(line!(), c"");
    knl_UnlockOBJ(lock());
    trace_was(line!(), c"c");
    reap(t);
}

/// A task waiting for a lock still counts as READY. Calls that move it in the
/// ready queue take it out of the lock's queue, and it must try again.
unsafe extern "C" fn lock_wait_disturbed() {
    init_lock();

    // Suspended: it gets the lock only once resumed
    trace_reset();
    knl_LockOBJ(lock());
    let t = spawn(contender, HIGH_PRI, 0);
    eq!(tk_sus_tsk(t), E_OK);
    knl_UnlockOBJ(lock());
    trace_was(line!(), c"");
    eq!(tk_rsm_tsk(t), E_OK);
    trace_was(line!(), c"c");
    reap(t);

    // Priority changed: it asks for the lock again
    trace_reset();
    knl_LockOBJ(lock());
    let t = spawn(contender, HIGH_PRI, 0);
    eq!(tk_chg_pri(t, HIGH_PRI - 1), E_OK);
    trace_was(line!(), c""); // the holder still runs first
    knl_UnlockOBJ(lock());
    trace_was(line!(), c"c");
    reap(t);

    // Terminated: the lock is left free
    trace_reset();
    knl_LockOBJ(lock());
    let t = spawn(contender, HIGH_PRI, 0);
    eq!(tk_ter_tsk(t), E_OK);
    knl_UnlockOBJ(lock());
    trace_was(line!(), c"");
    eq!(tk_del_tsk(t), E_OK);
    knl_LockOBJ(lock());
    knl_UnlockOBJ(lock());
}

#[cfg(all(use_fix_memorypool, use_dbgspt))]
unsafe extern "C" fn locked_fixed_pool() {
    extern "C" {
        fn tk_cre_mpf(packet: *const T_CMPF) -> ID;
        fn tk_del_mpf(mpfid: ID) -> ER;
        fn tk_get_mpf(mpfid: ID, block: *mut *mut c_void, tmout: TMO) -> ER;
        fn tk_rel_mpf(mpfid: ID, block: *mut c_void) -> ER;
        fn td_ref_mpf(mpfid: ID, packet: *mut TD_RMPF) -> ER;
        fn knl_mpf_objlock(mpfid: ID) -> *mut OBJLOCK;
    }

    let mut c: T_CMPF = core::mem::zeroed();
    c.mpfatr = TA_RNG0;
    c.mpfcnt = 2;
    c.blfsz = 16;
    let id = tk_cre_mpf(&c);
    check!(id > 0);
    let mut p = null_mut();
    eq!(tk_get_mpf(id, &mut p, TMO_POL), E_OK);
    eq!(tk_rel_mpf(id, p.cast::<u8>().add(1).cast()), E_PAR); // not the start of a block
    let pool = knl_mpf_objlock(id);
    knl_LockOBJ(pool);
    let mut r: TD_RMPF = core::mem::zeroed();
    eq!(td_ref_mpf(id, &mut r), E_CTX);
    knl_UnlockOBJ(pool);
    tk_del_mpf(id);
}

unsafe extern "C" fn sleeper(_: INT, _: *mut c_void) {
    GOT.store(tk_slp_tsk(TMO_FEVR), Relaxed);
    tk_ext_tsk();
}

/// Counters at their limit and task states that should be impossible.
unsafe extern "C" fn guarded_states() {
    let t = spawn(sleeper, LOW_PRI, 0);
    let task = tcb(t);

    tk_dly_tsk(TICK_MS); // now asleep

    addr_of_mut!((*task).wupcnt).write_volatile(INT::MAX);
    tk_rel_wai(t);
    tk_ter_tsk(t);
    tk_sta_tsk(t, 0); // clears wupcnt
    addr_of_mut!((*task).suscnt).write_volatile(INT::MAX);
    eq!(tk_sus_tsk(t), E_QOVR);
    addr_of_mut!((*task).suscnt).write_volatile(0);
    addr_of_mut!((*task).wupcnt).write_volatile(INT::MAX);
    eq!(tk_wup_tsk(t), E_QOVR);
    addr_of_mut!((*task).wupcnt).write_volatile(0);

    interrupts_disabled(|| {
        let state = (*task).state;
        (*task).state = 0x40; // no such state
        eq!(tk_rsm_tsk(t), E_SYS);
        eq!(tk_frsm_tsk(t), E_SYS);
        (*task).state = state;
        (*task).klock |= KLOCKED; // holds a kernel object lock
        eq!(tk_ter_tsk(t), E_OBJ);
        (*task).klock &= !KLOCKED;
    });
    reap(t);
}

/// `knl_timer_delete`, for the task's own timeout.
unsafe fn timer_delete(task: *mut TCB) {
    let entry = &raw mut (*task).wtmeb.queue;
    (*(*entry).prev).next = (*entry).next;
    (*(*entry).next).prev = (*entry).prev;
}

/// A task suspended just before it starts to wait must become WAIT-SUSPEND.
unsafe extern "C" fn wait_while_suspended() {
    interrupts_disabled(|| {
        let me = knl_ctxtsk;
        (*me).state = TS_SUSPEND;
        knl_make_wait(10, 0);
        eq!((*me).state, TS_WAITSUS);
        timer_delete(me);

        (*me).state = TS_SUSPEND;
        knl_make_wait_reltim(10, 0);
        eq!((*me).state, TS_WAITSUS);
        timer_delete(me);
        (*me).state = TS_READY;
    });
}

unsafe extern "C" fn release_with_error() {
    GOT.store(1, Relaxed);
    let t = spawn(sleeper, HIGH_PRI, 0);
    critical_section(|| knl_wait_release_ok_ercd(tcb(t), E_IO));
    eq!(GOT.load(Relaxed), E_IO);
    reap(t);
}

/// Every task starts in system mode, so user time is never charged otherwise.
#[cfg(all(use_dbgspt, use_func_td_inf_tsk))]
unsafe extern "C" fn user_time() {
    extern "C" {
        fn tk_cre_tsk(packet: *const T_CTSK) -> ID;
        fn td_inf_tsk(tskid: ID, packet: *mut TD_ITSK, clear: BOOL) -> ER;
    }
    unsafe extern "C" fn user_loop(_: INT, _: *mut c_void) {
        extern "C" {
            fn tk_get_otm(time: *mut SYSTIM) -> ER;
        }
        let mut start = SYSTIM { hi: 0, lo: 0 };
        let mut now = SYSTIM { hi: 0, lo: 0 };
        tk_get_otm(&mut start);
        loop {
            tk_get_otm(&mut now);
            if now.lo.wrapping_sub(start.lo) >= 100 {
                break;
            }
        }
        tk_slp_tsk(TMO_FEVR); // exiting would clear the times
        tk_ext_tsk();
    }

    let mut c: T_CTSK = core::mem::zeroed();
    c.tskatr = TA_HLNG | TA_RNG3;
    c.task = core::mem::transmute::<TaskEntry, FP>(user_loop);
    c.itskpri = HIGH_PRI;
    c.stksz = 1024;
    let t = tk_cre_tsk(&c);
    check!(t > 0);
    (*tcb(t)).isysmode = 0;
    (*tcb(t)).sysmode = 0;
    eq!(tk_sta_tsk(t, 0), E_OK); // runs until it sleeps
    let mut it = TD_ITSK { stime: 0, utime: 0 };
    eq!(td_inf_tsk(t, &mut it, TRUE), E_OK);
    check!(it.utime > 0);
    eq!(td_inf_tsk(t, &mut it, FALSE), E_OK);
    eq!(it.utime, 0); // cleared
    reap(t);
}

#[no_mangle]
static white_tests: [Test; 9] = [
    test(c"internal memory allocator", internal_allocator),
    test(c"object lock contention", object_lock_contention),
    test(
        c"lock waiter suspended, moved and terminated",
        lock_wait_disturbed,
    ),
    test(c"fixed pool referenced while locked", locked_fixed_pool),
    test(c"overflow counters and invalid task states", guarded_states),
    test(c"wait entered by a suspended task", wait_while_suspended),
    test(c"wait released with an error code", release_with_error),
    test(c"user time of a task in user mode", user_time),
    END,
];
