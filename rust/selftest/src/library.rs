//! The kernel's memory, string and bit string functions.

use core::ptr::addr_of_mut;

use core::ffi::{c_char, c_int, c_void};

use trs_types::{INT, SZ, W};

use super::*;

extern "C" {
    fn knl_memset(s: *mut c_void, c: c_int, n: SZ) -> *mut c_void;
    fn knl_memcpy(dst: *mut c_void, src: *const c_void, n: SZ) -> *mut c_void;
    fn knl_strncpy(dst: *mut c_char, src: *const c_char, n: SZ) -> *mut c_char;
    fn knl_bitset(base: *mut c_void, offset: W);
    fn knl_bitclr(base: *mut c_void, offset: W);
    fn knl_bitsearch1(base: *const c_void, offset: W, width: W) -> W;
}

const GUARD: u8 = 0xa5;
const SIZE: usize = 64;

static mut AREA: [u8; SIZE] = [0; SIZE];
static mut SOURCE: [u8; SIZE] = [0; SIZE];

// Only the test task runs these, one at a time
unsafe fn area() -> *mut u8 {
    addr_of_mut!(AREA).cast()
}

unsafe fn source() -> *mut u8 {
    addr_of_mut!(SOURCE).cast()
}

unsafe fn fill(n: usize, v: u8) {
    for i in 0..n {
        area().add(i).write_volatile(v);
    }
}

unsafe fn byte(i: usize) -> u8 {
    area().add(i).read_volatile()
}

/// True if `area[from..to]` all hold `v`.
unsafe fn holds(from: usize, to: usize, v: u8) -> bool {
    (from..to).all(|i| byte(i) == v)
}

unsafe extern "C" fn set_memory() {
    let mut bad = 0;
    for off in 8..12 {
        for len in 0..=40 {
            fill(SIZE, GUARD);
            let to = area().add(off);
            if knl_memset(to.cast(), 0x13c, len as SZ) != to.cast() {
                bad += 1;
            }
            if !holds(0, off, GUARD)
                || !holds(off, off + len, 0x3c)
                || !holds(off + len, SIZE, GUARD)
            {
                bad += 1;
            }
        }
    }
    knl_memset(area().add(8).cast(), 0, -1);
    eq!(bad, 0);
    eq!(byte(11), 0x3c);
}

unsafe extern "C" fn copy_memory() {
    let mut bad = 0;
    for i in 0..SIZE {
        source().add(i).write_volatile(i as u8);
    }
    for off in 8..12 {
        for len in 0..=40 {
            fill(SIZE, GUARD);
            let (to, from) = (area().add(off), source().add(off & 1));
            if knl_memcpy(to.cast(), from.cast(), len as SZ) != to.cast() {
                bad += 1;
            }
            bad += (0..len)
                .filter(|&i| byte(off + i) != source().add((off & 1) + i).read_volatile())
                .count();
            if !holds(0, off, GUARD) || !holds(off + len, SIZE, GUARD) {
                bad += 1;
            }
        }
    }
    knl_memcpy(area().cast(), source().cast(), -1);
    eq!(bad, 0);
    eq!(byte(0), GUARD);

    // It copies forwards, a byte at a time, even when the areas overlap
    for i in 0..8 {
        area().add(i).write_volatile(i as u8 + 1);
    }
    knl_memcpy(area().cast(), area().add(1).cast(), 6);
    check!(byte(0) == 2 && byte(5) == 7 && byte(6) == 7);
    knl_memcpy(area().add(1).cast(), area().cast(), 6);
    check!(holds(0, 7, 2));
}

unsafe extern "C" fn copy_strings() {
    let s = area().cast();

    // Shorter than the limit: the rest is zeroed
    fill(SIZE, GUARD);
    check!(knl_strncpy(s, c"ab".as_ptr(), 6) == s);
    check!(byte(1) == b'b' && holds(2, 6, 0) && byte(6) == GUARD);
    // Longer than or equal to the limit: no terminator
    fill(SIZE, GUARD);
    knl_strncpy(s, c"abcd".as_ptr(), 2);
    check!(byte(0) == b'a' && byte(1) == b'b' && byte(2) == GUARD);
    fill(SIZE, GUARD);
    knl_strncpy(s, c"ab".as_ptr(), 2);
    check!(byte(1) == b'b' && byte(2) == GUARD);
    knl_strncpy(s, c"zz".as_ptr(), 0);
    knl_strncpy(s, c"zz".as_ptr(), -1);
    eq!(byte(0), b'a');
}

unsafe fn bit_of(n: INT) -> bool {
    (byte(n as usize / 8) >> (n & 7)) & 1 != 0
}

unsafe extern "C" fn set_and_clear_bits() {
    let mut bad = 0;
    for n in 0..40 {
        fill(8, 0);
        knl_bitset(area().cast(), n);
        bad += (0..64).filter(|&i| bit_of(i) != (i == n)).count();
        fill(8, 0xff);
        knl_bitclr(area().cast(), n);
        bad += (0..64).filter(|&i| bit_of(i) != (i != n)).count();
    }
    eq!(bad, 0);
    fill(8, 0);
    knl_bitset(area().cast(), -1);
    knl_bitclr(area().cast(), -1);
    check!(holds(0, 8, 0));
}

/// Where the first set bit is, counting from `offset`.
unsafe fn first_set(offset: W, width: W) -> W {
    (0..width).find(|&i| bit_of(offset + i)).unwrap_or(-1)
}

unsafe extern "C" fn search_bits() {
    let mut bad = 0;
    // One bit set anywhere at or after the start, and no bits at all
    for offset in 0..20 {
        for bit in offset..=48 {
            fill(8, 0);
            if bit < 48 {
                knl_bitset(area().cast(), bit);
            }
            for width in 0..=40 {
                if knl_bitsearch1(area().cast(), offset, width) != first_set(offset, width) {
                    bad += 1;
                }
            }
        }
    }
    eq!(bad, 0);
    eq!(knl_bitsearch1(area().cast(), -1, 8), -1);
    eq!(knl_bitsearch1(area().cast(), 0, -1), -1);
}

unsafe extern "C" fn search_past_earlier_bits() {
    // A set bit before the start, in the same byte
    fill(8, 0);
    knl_bitset(area().cast(), 0);
    eq!(knl_bitsearch1(area().cast(), 3, 20), -1);
    knl_bitset(area().cast(), 17);
    eq!(knl_bitsearch1(area().cast(), 3, 20), 14);
}

#[no_mangle]
static lib_tests: [Test; 7] = [
    test(c"memory fill", set_memory),
    test(c"memory copy", copy_memory),
    test(c"strings", copy_strings),
    test(c"bit set and clear", set_and_clear_bits),
    test(c"bit search", search_bits),
    test(c"bit search past earlier bits", search_past_earlier_bits),
    END,
];
