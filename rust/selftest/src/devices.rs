//! What `tests/api/devio.c` needs to reach inside the device manager.

use trs_types::{BOOL, INT, QUEUE};

extern "C" {
    static mut knl_DisSusCnt: INT;
    /// The block starts with the queue of open devices
    static mut knl_resource_control_block: QUEUE;
    fn knl_GetResCB() -> *mut QUEUE;
}

#[no_mangle]
unsafe extern "C" fn selftest_set_suspend_disable_count(count: INT) {
    knl_DisSusCnt = count;
}

/// Make the resource block look as it does before the manager starts.
#[no_mangle]
unsafe extern "C" fn selftest_forget_resource_block() {
    knl_resource_control_block.next = core::ptr::null_mut();
}

#[no_mangle]
unsafe extern "C" fn selftest_resource_block_is_the_kernels() -> BOOL {
    core::ptr::eq(
        knl_GetResCB(),
        core::ptr::addr_of!(knl_resource_control_block),
    )
    .into()
}
