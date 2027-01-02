// The constants of config/config_tm.h, which tools/gen_headers.py writes from this file.

/// Use serial communication device
pub const TM_COM_SERIAL_DEV: i32 = 1;
/// Do not use communication port
pub const TM_COM_NO_DEV: i32 = 0;
/// Use tm_printf() & tm_sprintf() calls
pub const USE_TM_PRINTF: i32 = 1;
/// Output Buffer size in stack
pub const TM_OUTBUF_SZ: i32 = 0;
