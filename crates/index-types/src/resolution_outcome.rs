//! `ResolutionOutcome`: whether a cold build or a sync resolved its references, and what came of it.

use ::resolve::store_driver::StoreResolution;

/// The resolution step's result in an `IndexResult`.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolutionOutcome {
    /// Resolution did not run; the references stay pending in the store for a later run.
    NotRun {
        /// Why: resolution was turned off, the build was cancelled first, or a sync changed nothing.
        reason: String,
    },
    /// Resolution ran over every pending reference: what `resolve_store_references` reports (stats, edges written,
    /// duplicate and dropped edges, rows deleted and parked, the index's counts after the run). After a cold build,
    /// `stats.by_method` also carries `callback-synthesis` when synthesis succeeded: the count it
    /// reports writing, store-ignored duplicates included.
    Ran(StoreResolution),
    /// Resolution stopped on a store error: a write that failed, or a read error the `StoreContext` kept because
    /// the `ResolutionContext` trait cannot return it (`take_error`). The batches before it stay written, the rest
    /// of the references stay pending for the next run, and the build's or the sync's `success` is false.
    Failed {
        /// The store error, as text.
        error: String,
    },
}
