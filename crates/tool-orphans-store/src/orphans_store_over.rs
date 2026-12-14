//! `orphans_store_over`: the constructor of `OrphansStoreOver` (fork store.ts `storeOn`).

use graph_api::{EdgeReads, FileReads, NodeReads, ReferenceReads};

use super::OrphansStoreOver;

/// The orphan queries over `reads`, using the same tail function as reference parking.
pub fn orphans_store_over<R: FileReads + NodeReads + EdgeReads + ReferenceReads + ?Sized>(
    reads: &R,
    reference_tail: fn(&str, Option<&str>) -> String,
) -> OrphansStoreOver<'_, R> {
    OrphansStoreOver { reads, reference_tail }
}
