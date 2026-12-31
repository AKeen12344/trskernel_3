//! The debug monitor's serial port, USART2, polled (was
//! `lib/libtm/sysdepend/iote_stm32l4/tm_com.c`).

use core::ptr::{read_volatile, write_volatile};

use trs_types::{INT, UB};

const USART2: usize = 0x4000_4400;
const CR1: *mut u32 = USART2 as *mut u32;
const CR2: *mut u32 = (USART2 + 0x04) as *mut u32;
const CR3: *mut u32 = (USART2 + 0x08) as *mut u32;
const BRR: *mut u32 = (USART2 + 0x0C) as *mut u32;
const ISR: *const u32 = (USART2 + 0x1C) as *const u32;
const RDR: *const u32 = (USART2 + 0x24) as *const u32;
const TDR: *mut u32 = (USART2 + 0x28) as *mut u32;

const CR1_UE: u32 = 0x01;
const CR1_RE: u32 = 0x04;
const CR1_TE: u32 = 0x08;

const ISR_RXNE: u32 = 0x20;
const ISR_TC: u32 = 0x40;
const ISR_TXE: u32 = 0x80;

const BAUD: u32 = 115_200;
/// The clock of the port, in Hz (`TMCLK`)
const CLOCK: u32 = 80_000_000;

unsafe fn wait_for(flag: u32) {
    while read_volatile(ISR) & flag == 0 {}
}

#[no_mangle]
unsafe extern "C" fn tm_snd_dat(mut buf: *const UB, mut size: INT) {
    while size > 0 {
        wait_for(ISR_TXE);
        write_volatile(TDR, u32::from(*buf));
        wait_for(ISR_TC);
        buf = buf.add(1);
        size -= 1;
    }
}

#[no_mangle]
unsafe extern "C" fn tm_rcv_dat(mut buf: *mut UB, mut size: INT) {
    while size > 0 {
        wait_for(ISR_RXNE);
        *buf = read_volatile(RDR) as UB;
        buf = buf.add(1);
        size -= 1;
    }
}

#[no_mangle]
unsafe extern "C" fn tm_com_init() {
    // 8 bits, no parity, one stop bit, no flow control, no interrupts
    write_volatile(CR1, 0);
    write_volatile(CR2, 0);
    write_volatile(CR3, 0);
    write_volatile(BRR, (CLOCK + BAUD / 2) / BAUD);
    write_volatile(CR1, CR1_UE | CR1_RE | CR1_TE);
}
