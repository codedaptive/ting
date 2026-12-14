//! `ExtractCancel::is_set`: whether the extraction should stop.

use crate::ExtractCancel;
use std::sync::atomic::Ordering;

impl ExtractCancel {
    /// True once `set` was called on this token or a clone.
    pub fn is_set(&self) -> bool {
        self.flag.load(Ordering::Relaxed)
    }
}
