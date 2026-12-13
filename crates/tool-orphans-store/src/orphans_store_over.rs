//! `orphans_store_over`: the constructor of `OrphansStoreOver` (fork store.ts `storeOn`).

use ::store::{EdgeReads, NodeReads, ReferenceReads};

use super::OrphansStoreOver;

/// The orphan queries over `reads`, which stays the caller's.
pub fn orphans_store_over<R: NodeReads + EdgeReads + ReferenceReads + ?Sized>(reads: &R) -> OrphansStoreOver<'_, R> {
    OrphansStoreOver { reads }
}
