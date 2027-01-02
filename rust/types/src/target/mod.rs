//! What the C headers say about each processor and board: one module for
//! each header, under `include/sys/sysdepend` and `include/tk/sysdepend`.

// Register tables write the first register of a block as `BASE + 0x0000`
#![allow(clippy::identity_op)]

pub mod profile;
pub mod armv7m {
    pub mod machine;
    pub mod profile;
    pub mod sysdef;
    pub mod syslib;
}
pub mod esp32c6 {
    pub mod profile;
    pub mod sysdef;
    pub mod syslib;
}
pub mod iote_esp32c6 {
    pub mod machine;
    pub mod profile;
    pub mod sysdef;
}
pub mod iote_stm32l4 {
    pub mod machine;
    pub mod profile;
    pub mod sysdef;
}
pub mod riscv {
    pub mod machine;
    pub mod profile;
    pub mod sysdef;
    pub mod syslib;
}
pub mod stm32l4 {
    pub mod profile;
    pub mod sysdef;
    pub mod syslib;
}
