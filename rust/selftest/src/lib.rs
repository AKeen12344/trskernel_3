//! Tests of what the system calls cannot reach. They are part of the test
//! images only, and use the framework of `tests/api/test.h`: each table here is
//! one of its `TEST` arrays.

#![no_std]
// The tables are named as test.h names them
#![allow(non_upper_case_globals)]

use core::ffi::{c_char, c_void, CStr};

use trs_types::{ID, INT, PRI};

#[cfg(use_device)]
mod devices;
mod library;
mod white;

/// `TEST`
#[repr(C)]
pub struct Test {
    name: *const c_char,
    run: Option<unsafe extern "C" fn()>,
}

// The tables are never written to
unsafe impl Sync for Test {}

const fn test(name: &'static CStr, run: unsafe extern "C" fn()) -> Test {
    Test {
        name: name.as_ptr(),
        run: Some(run),
    }
}

/// The entry that ends a table.
const END: Test = Test {
    name: core::ptr::null(),
    run: None,
};

type TaskEntry = unsafe extern "C" fn(INT, *mut c_void);

const HIGH_PRI: PRI = 5;
const LOW_PRI: PRI = 15;
const TICK_MS: u32 = 10;

extern "C" {
    fn test_fail(file: *const c_char, line: INT, expr: *const c_char, got: i32, want: i32);
    fn trace(c: c_char);
    fn trace_reset();
    fn trace_is(file: *const c_char, line: INT, want: *const c_char);
    fn spawn(entry: TaskEntry, pri: PRI, stacd: INT) -> ID;
    fn reap(tskid: ID);
}

/// `EQ` of `test.h`.
macro_rules! eq {
    ($got:expr, $want:expr) => {{
        let (got, want) = (($got) as i32, ($want) as i32);
        if got != want {
            $crate::fail(line!(), concat!(stringify!($got), "\0"), got, want);
        }
    }};
}
/// `CHECK` of `test.h`.
macro_rules! check {
    ($condition:expr) => {
        eq!($condition, true)
    };
}
use {check, eq};

/// `file!()` differs between the modules, so the message names this directory.
unsafe fn fail(line: u32, expr: &'static str, got: i32, want: i32) {
    let file = c"rust/kernel/src/selftest";
    test_fail(file.as_ptr(), line as INT, expr.as_ptr().cast(), got, want);
}

/// `TRACE_IS`
unsafe fn trace_was(line: u32, want: &CStr) {
    let file = c"rust/kernel/src/selftest";
    trace_is(file.as_ptr(), line as INT, want.as_ptr());
}
