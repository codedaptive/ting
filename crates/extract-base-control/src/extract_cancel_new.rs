//! `ExtractCancel::new`: a fresh token nobody has set.

use crate::ExtractCancel;

impl ExtractCancel {
    /// An unset token.
    pub fn new() -> Self {
        Self::default()
    }
}
