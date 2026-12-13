//! Store-backed synthesis read state (fork 4fdda779, callback-synthesizer.ts).

use std::sync::Mutex;

use ::store::{Store, StoreError};

/// Public Store reads for synthesis, with the first read error retained for the write gate (4fdda779).
pub struct StoreSynthesisGraph<'a> {
    pub(crate) store: &'a Store,
    pub(crate) error: Mutex<Option<StoreError>>,
}
