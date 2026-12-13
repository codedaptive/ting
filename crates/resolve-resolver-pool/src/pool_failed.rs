//! `PoolFailed`: why the pool could not resolve a batch.

use std::fmt;

/// A worker failed, panicked or exited while a batch was out, or the pool had already failed. The failure is
/// permanent: the caller resolves the rest of the run on its own thread (the fork drops its pool for good,
/// resolution/index.ts:2881-2882, 2902-2906). The reason is text because a store error need not cross threads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolFailed {
    /// What went wrong, naming the worker and chunk where known.
    pub reason: String,
}

impl fmt::Display for PoolFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "resolver pool failed: {}", self.reason)
    }
}
