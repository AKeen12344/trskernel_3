//! `tm_printf()` and `tm_sprintf()` (was `libtm_printf.c`): a small printf.
//!
//! Not supported: the floating point and `n` conversions, and the `hh`, `ll`,
//! `j`, `z`, `t` and `L` size qualifiers.
//!
//! Widths, precisions and the output length are 16 bits and wrap, as in the C.

#[cfg(not(use_tm_printf))]
use trs_types::{INT, UB};

#[cfg(use_tm_printf)]
mod enabled {
    use core::ffi::VaList;

    use crate::console::{tm_putchar, tm_putstring};
    use trs_types::{INT, TM_OUTBUF_SZ, UB};

    /// Where the output goes, a piece at a time. A null piece asks for buffered
    /// output to be written out.
    type Out<'a> = dyn FnMut(*const UB, INT) + 'a;

    // Flags
    const LEFT: u8 = 0x01;
    const PLUS: u8 = 0x02;
    const SPACE: u8 = 0x04;
    const PREFIX: u8 = 0x08;
    const ZERO: u8 = 0x10;

    // Added to a number's base
    const SHOW_PREFIX: u8 = 0x80;
    const UPPER_CASE: u8 = 0x40;

    /// Room for the longest number: 32 bits in octal
    const MAX_DIGITS: usize = 14;

    /// Write the digits of `value` backwards from `end`; return the first.
    unsafe fn digits(end: *mut UB, mut value: u32, base: u8) -> *mut UB {
        const DIGITS: &[u8; 32] = b"0123456789abcdef0123456789ABCDEF";
        let caps = usize::from((base & UPPER_CASE) >> 2);
        let base = u32::from(base & 0x3F);
        let digit = |n: u32| DIGITS[(n as usize + caps) & 0x1F];

        let mut p = end;
        while value >= base {
            p = p.sub(1);
            *p = digit(value % base);
            value /= base;
        }
        p = p.sub(1);
        *p = digit(value);
        p
    }

    /// The next character of the format.
    unsafe fn next(format: &mut *const UB) -> UB {
        let c = **format;
        *format = format.add(1);
        c
    }

    /// Read a decimal number that starts with `c`; return the character after it.
    unsafe fn decimal(format: &mut *const UB, mut c: UB) -> (i16, UB) {
        let mut n: i16 = 0;
        while c.is_ascii_digit() {
            n = (i32::from(n) * 10 + i32::from(c - b'0')) as i16;
            c = next(format);
        }
        (n, c)
    }

    /// Write `text` `count` times, if `count` is above zero.
    fn repeat(out: &mut Out, text: &UB, mut count: i16) {
        loop {
            count = count.wrapping_sub(1);
            if count < 0 {
                break;
            }
            out(text, 1);
        }
    }

    unsafe fn format_to(out: &mut Out, mut format: *const UB, mut ap: VaList) {
        // The start of the plain text not yet written
        let mut plain: *const UB = core::ptr::null();

        loop {
            let mut c = next(&mut format);
            if c == 0 {
                break;
            }
            if c != b'%' {
                if plain.is_null() {
                    plain = format.sub(1);
                }
                continue;
            }
            if !plain.is_null() {
                out(plain, format.offset_from(plain) as INT - 1);
                plain = core::ptr::null();
            }

            let mut flags = 0;
            loop {
                c = next(&mut format);
                flags |= match c {
                    b'-' => LEFT,
                    b'+' => PLUS,
                    b' ' => SPACE,
                    b'#' => PREFIX,
                    b'0' => ZERO,
                    _ => break,
                };
            }

            let mut width: i16;
            if c == b'*' {
                width = ap.next_arg::<INT>() as i16;
                if width < 0 {
                    width = width.wrapping_neg();
                    flags |= LEFT;
                }
                c = next(&mut format);
            } else {
                (width, c) = decimal(&mut format, c);
            }

            let mut precision: i16 = -1;
            if c == b'.' {
                c = next(&mut format);
                if c == b'*' {
                    precision = (ap.next_arg::<INT>() as i16).max(0);
                    c = next(&mut format);
                } else {
                    (precision, c) = decimal(&mut format, c);
                }
                flags &= !ZERO; // no zero padding
            }

            let mut qualifier = 0;
            if c == b'h' || c == b'l' {
                qualifier = c;
                c = next(&mut format);
            }

            let mut base: u8 = 10;
            let mut sign: UB = 0;
            let mut buffer = [0 as UB; MAX_DIGITS];
            let mut end = buffer.as_mut_ptr().add(MAX_DIGITS);
            let start: *const UB;

            match c {
                b'i' | b'd' | b'u' | b'X' | b'x' | b'o' => {
                    let signed = c == b'i' || c == b'd';
                    let mut value = ap.next_arg::<u32>();
                    if qualifier == b'h' {
                        value = if signed {
                            value as i16 as u32
                        } else {
                            u32::from(value as u16)
                        };
                    }
                    if signed {
                        if (value as i32) < 0 {
                            value = value.wrapping_neg();
                            sign = b'-';
                        } else if flags & PLUS != 0 {
                            sign = b'+';
                        } else if flags & SPACE != 0 {
                            sign = b' ';
                        }
                        if sign != 0 {
                            width = width.wrapping_sub(1);
                        }
                    } else if c != b'u' {
                        base = match c {
                            b'X' => 16 | UPPER_CASE,
                            b'x' => 16,
                            _ => 8,
                        };
                        if flags & PREFIX != 0 && value != 0 {
                            width = width.wrapping_sub(if base == 8 { 1 } else { 2 });
                            base |= SHOW_PREFIX;
                        }
                    }
                    // Zero with a precision of zero prints nothing
                    start = if value == 0 && precision == 0 {
                        end
                    } else {
                        digits(end, value, base)
                    };
                }
                b'p' => {
                    let value = ap.next_arg::<*const UB>() as usize as u32;
                    if value != 0 {
                        base = 16 | SHOW_PREFIX;
                        width = width.wrapping_sub(2);
                    }
                    start = digits(end, value, base);
                }
                b's' => {
                    end = ap.next_arg::<*mut UB>();
                    start = end;
                    if precision < 0 {
                        while *end != 0 {
                            end = end.add(1);
                        }
                    } else {
                        loop {
                            precision = precision.wrapping_sub(1);
                            if precision < 0 || *end == 0 {
                                break;
                            }
                            end = end.add(1);
                        }
                    }
                    // The precision only limits a string; below, what is left
                    // of it would be written as zeros
                    precision = 0;
                }
                b'c' => {
                    let p = end.sub(1);
                    *p = ap.next_arg::<INT>() as UB;
                    start = p;
                    precision = 0;
                }
                0 => {
                    format = format.sub(1);
                    continue;
                }
                _ => {
                    // Anything else starts a new piece of plain text
                    plain = format.sub(1);
                    continue;
                }
            }

            let length = end.cast_const().offset_from(start) as i16;
            let mut n = length;
            // What the precision asks for beyond a number's digits is zeros
            precision = precision.wrapping_sub(n);
            if precision > 0 {
                n = n.wrapping_add(precision);
            }
            width = width.wrapping_sub(n);

            if flags & (LEFT | ZERO) == 0 {
                repeat(out, &b' ', width);
                width = -1; // used up
            }
            if sign != 0 {
                out(&sign, 1);
            }
            if base & SHOW_PREFIX != 0 {
                out(&b'0', 1);
                if base & 0x10 != 0 {
                    out(if base & UPPER_CASE != 0 { &b'X' } else { &b'x' }, 1);
                }
            }

            let mut zeros = precision;
            if zeros <= 0 && flags & (LEFT | ZERO) == ZERO {
                zeros = width;
                width = 0;
            }
            repeat(out, &b'0', zeros);
            out(start, end.cast_const().offset_from(start) as INT);
            repeat(out, &b' ', width);
        }

        if !plain.is_null() {
            out(plain, format.offset_from(plain) as INT - 1);
        }
        if TM_OUTBUF_SZ > 0 {
            out(core::ptr::null(), 0);
        }
    }

    /// Add to the output length.
    fn count(total: &mut i16, length: INT) {
        *total = i32::from(*total).wrapping_add(length) as i16;
    }

    const BUFFER_SIZE: usize = TM_OUTBUF_SZ as usize;

    #[no_mangle]
    unsafe extern "C" fn tm_printf(format: *const UB, ap: ...) -> INT {
        let mut total: i16 = 0;
        // With TM_OUTBUF_SZ set, output is gathered into strings of that size
        let mut buffer = [0 as UB; BUFFER_SIZE];
        let mut used = 0;

        let mut out = |mut text: *const UB, mut length: INT| {
            if BUFFER_SIZE == 0 {
                count(&mut total, length);
                while length > 0 {
                    tm_putchar(INT::from(*text));
                    text = text.add(1);
                    length -= 1;
                }
                return;
            }
            let p = buffer.as_mut_ptr();
            if text.is_null() {
                if used > 0 {
                    *p.add(used) = 0;
                    tm_putstring(p);
                    used = 0;
                }
                return;
            }
            count(&mut total, length);
            while length > 0 {
                if used >= BUFFER_SIZE.saturating_sub(1) {
                    *p.add(used) = 0;
                    tm_putstring(p);
                    used = 0;
                }
                *p.add(used) = *text;
                used += 1;
                text = text.add(1);
                length -= 1;
            }
        };
        format_to(&mut out, format, ap);
        INT::from(total)
    }

    #[no_mangle]
    unsafe extern "C" fn tm_sprintf(str: *mut UB, format: *const UB, ap: ...) -> INT {
        let mut total: i16 = 0;
        let mut p = str;
        let mut out = |mut text: *const UB, mut length: INT| {
            count(&mut total, length);
            while length > 0 {
                *p = *text;
                p = p.add(1);
                text = text.add(1);
                length -= 1;
            }
        };
        format_to(&mut out, format, ap);
        *str.offset(isize::from(total)) = 0;
        INT::from(total)
    }
}

/// With `USE_TM_PRINTF` off, both calls only return an error.
#[cfg(not(use_tm_printf))]
#[no_mangle]
unsafe extern "C" fn tm_printf(_format: *const UB, _ap: ...) -> INT {
    -1
}

#[cfg(not(use_tm_printf))]
#[no_mangle]
unsafe extern "C" fn tm_sprintf(_str: *mut UB, _format: *const UB, _ap: ...) -> INT {
    -1
}
