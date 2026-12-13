//! `ExtractCancel`: the token that stops one file's extraction.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Stops an extraction that is running. The caller keeps a clone and calls `set` (made for sync's watched pool,
/// which gives up on a file at 3x its budget); clones share one flag.
#[derive(Clone, Debug, Default)]
pub struct ExtractCancel {
    pub(crate) flag: Arc<AtomicBool>,
}
