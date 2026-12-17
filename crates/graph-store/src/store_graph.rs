//! `StoreGraph`: a `GraphReader` over the index database, read through a store that never writes.

use std::sync::Mutex;

use ::store_handle::Store;
use ::store_kit::StoreError;

/// The graph as the index database holds it, read through a `Store` that never writes: a reader
/// (`Store::open_reader`, so a server reading it never takes the builder's lock), or an overlay's handle
/// (`LayeredStore::into_store` of `LayeredStore::open_reader`), which answers the overlay's merged view over its base.
/// Each `GraphReader` read is one store read, or a few batched ones; nothing is held in memory between reads.
///
/// **Store errors.** `GraphReader` returns no `Result`, because the algorithms read through it as the fork's do
/// through SQLite, which they never expect to fail. A failed store read (a SQLite error, a row the store cannot
/// decode) therefore gives that read's neutral result: `None`, an empty list or map, `0`, `false`. It never panics.
/// The first such error is kept until `take_error` hands it out, so a caller that must tell "nothing found" from
/// "could not read" (a tool handler reporting a broken index) asks after its reads; later errors while one is kept
/// are dropped, since they usually follow from the first.
pub struct StoreGraph {
    /// The store that never writes.
    pub(super) store: Store,
    /// The first read error not yet taken.
    pub(super) error: Mutex<Option<StoreError>>,
}
