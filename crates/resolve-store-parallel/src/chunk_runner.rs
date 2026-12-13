//! `ChunkRunner`: what a worker runs each message against.

use resolve_store_results::ChunkOut;
use ::shared_model::UnresolvedReference;

/// A worker resolves chunks and clears cached supertype answers between batches.
pub(crate) trait ChunkRunner {
    /// Resolves `refs` in input order, calling `tick(n)` as each `n` more are done; `Err` carries a store error's
    /// text.
    fn run(&self, refs: &[UnresolvedReference], tick: &mut dyn FnMut(usize)) -> Result<ChunkOut, String>;

    /// Drops the remembered supertype answers of `ids`.
    fn forget_supertypes(&self, ids: &[String]);
}
