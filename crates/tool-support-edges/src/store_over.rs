//! `store_over`: the constructor of `BlastStoreOver`, the blast walk's queries over the index's read traits (fork
//! store.ts `storeOver`).

use graph_api::{EdgeReads, NodeReads};

use crate::BlastStoreOver;

/// The blast walk's queries over `reads`, which stays the caller's.
pub fn store_over<R: NodeReads + EdgeReads + ?Sized>(reads: &R) -> BlastStoreOver<'_, R> {
    BlastStoreOver { reads }
}
