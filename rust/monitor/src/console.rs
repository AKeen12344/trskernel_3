//! Character and line input and output (was `libtm.c`).

use trs_kernel::cpu::interrupts_disabled;
use trs_types::{INT, UB};

const CR: UB = 0x0D;
const LF: UB = 0x0A;
/// Ctrl-C
const ETX: UB = 0x03;

extern "C" {
    fn tm_com_init();
    fn tm_snd_dat(buf: *const UB, size: INT);
    fn tm_rcv_dat(buf: *mut UB, size: INT);
}

#[no_mangle]
unsafe extern "C" fn libtm_init() {
    tm_com_init();
}

/// Wait for a character. Polling (`wait == 0`) is not supported.
#[no_mangle]
unsafe extern "C" fn tm_getchar(_wait: INT) -> INT {
    let mut c: UB = 0;
    interrupts_disabled(|| tm_rcv_dat(&mut c, 1));
    INT::from(c)
}

/// Read and echo a line, up to CR. Returns its length, or -1 on Ctrl-C.
#[no_mangle]
unsafe extern "C" fn tm_getline(buff: *mut UB) -> INT {
    interrupts_disabled(|| {
        let mut p = buff;
        let mut length = 0;
        loop {
            tm_rcv_dat(p, 1);
            tm_snd_dat(p, 1); // echo back
            if *p == CR {
                tm_snd_dat(&LF, 1);
                break;
            }
            if *p == ETX {
                length = -1;
                break;
            }
            p = p.add(1);
            length += 1;
        }
        *p = 0;
        length
    })
}

/// Write a character, with a CR before each LF.
#[no_mangle]
pub(crate) unsafe extern "C" fn tm_putchar(c: INT) -> INT {
    let c = c as UB;
    interrupts_disabled(|| {
        if c == LF {
            tm_snd_dat(&CR, 1);
        }
        tm_snd_dat(&c, 1);
    });
    0
}

#[no_mangle]
pub(crate) unsafe extern "C" fn tm_putstring(buff: *const UB) -> INT {
    interrupts_disabled(|| {
        let mut p = buff;
        while *p != 0 {
            tm_putchar(INT::from(*p));
            p = p.add(1);
        }
    });
    0
}

/// The "no device" port: output is dropped and nothing is read.
#[cfg(tm_com_no_dev)]
mod no_device {
    use trs_types::{INT, UB};

    #[no_mangle]
    extern "C" fn tm_snd_dat(_buf: *const UB, _size: INT) {}

    #[no_mangle]
    extern "C" fn tm_rcv_dat(_buf: *mut UB, _size: INT) {}

    #[no_mangle]
    extern "C" fn tm_com_init() {}
}
