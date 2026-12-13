//! `ExtractCancel::set`: cancel the extraction holding this token or any clone of it.

use crate::ExtractCancel;
use std::sync::atomic::Ordering;

impl ExtractCancel {
    /// Sets the shared flag. Relaxed is enough: the flag guards no other data, and the walk only needs to see it
    /// eventually.
    pub fn set(&self) {
        self.flag.store(true, Ordering::Relaxed);
    }
}
