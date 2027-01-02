//! Intrusive doubly linked ring queues.
//!
//! # Safety
//! Every queue pointer, and every link reachable from it, must be valid, and
//! nothing else may change the queue during the call (the kernel holds its
//! lock or has interrupts disabled).

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ptr;
use trs_types::QUEUE;

/// Make `que` empty, or an entry that is in no queue.
pub unsafe fn init(que: *mut QUEUE) {
    (*que).next = que;
    (*que).prev = que;
}

pub unsafe fn is_empty(que: *const QUEUE) -> bool {
    ptr::eq((*que).next, que)
}

/// Insert `entry` just before `que`: at the end, if `que` is the queue's head.
pub unsafe fn insert(entry: *mut QUEUE, que: *mut QUEUE) {
    (*entry).prev = (*que).prev;
    (*entry).next = que;
    (*(*que).prev).next = entry;
    (*que).prev = entry;
}

/// Take `entry` out of its queue. Its own links are left as they were, so
/// [`init`] it before removing it again.
pub unsafe fn remove(entry: *mut QUEUE) {
    if !is_empty(entry) {
        (*(*entry).prev).next = (*entry).next;
        (*(*entry).next).prev = (*entry).prev;
    }
}

/// Take out and return the entry after `que`, or null if the queue is empty.
pub unsafe fn remove_next(que: *mut QUEUE) -> *mut QUEUE {
    if is_empty(que) {
        return ptr::null_mut();
    }
    let entry = (*que).next;
    (*que).next = (*entry).next;
    (*(*entry).next).prev = que;
    entry
}
