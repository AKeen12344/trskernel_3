//! Memory and string functions (was `kernel/tstdlib/string.c`), with the C
//! names.
//!
//! # Safety
//! Every function takes C pointers: the areas and strings they point to must
//! be valid for the lengths used, and strings must end with a zero byte.

use core::ffi::{c_char, c_int, c_void};
use trs_types::SZ;

/// Fill `n` bytes with the low byte of `c`. Nothing is done if `n` is negative.
#[no_mangle]
pub unsafe extern "C" fn knl_memset(s: *mut c_void, c: c_int, n: SZ) -> *mut c_void {
    if n > 0 {
        s.cast::<u8>().write_bytes(c as u8, n as usize);
    }
    s
}

/// Copy `n` bytes forwards, one at a time. The areas may overlap, and callers
/// then get what a forward copy gives, so this is not `copy_nonoverlapping`.
#[no_mangle]
pub unsafe extern "C" fn knl_memcpy(dst: *mut c_void, src: *const c_void, n: SZ) -> *mut c_void {
    let (to, from) = (dst.cast::<u8>(), src.cast::<u8>());
    for i in 0..n.max(0) as usize {
        to.add(i).write(from.add(i).read());
    }
    dst
}

/// Write exactly `n` bytes: the string, cut short (without a terminator) or
/// padded with zeros.
#[no_mangle]
pub unsafe extern "C" fn knl_strncpy(dst: *mut c_char, src: *const c_char, n: SZ) -> *mut c_char {
    let n = n.max(0) as usize;
    let mut i = 0;
    while i < n {
        let c = *src.add(i);
        *dst.add(i) = c;
        i += 1;
        if c == 0 {
            break;
        }
    }
    while i < n {
        *dst.add(i) = 0;
        i += 1;
    }
    dst
}
