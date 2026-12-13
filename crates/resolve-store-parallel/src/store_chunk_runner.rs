//! `StoreChunkRunner`: a worker's resolver over its own store reader.

use crate::chunk_runner::ChunkRunner;
use crate::resolve_chunk::resolve_chunk;
use resolve_store_results::ChunkOut;
use resolve_driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::shared::UnresolvedReference;

/// The context and resolver one worker built on its own thread over its own reader; neither leaves that thread.
pub(crate) struct StoreChunkRunner<'r, 's> {
    pub ctx: &'r StoreContext<'s>,
    pub resolver: &'r ReferenceResolver<'r>,
}

impl ChunkRunner for StoreChunkRunner<'_, '_> {
    /// `resolve_chunk`, then the first store error a read met while resolving, as text: a read that met one answered
    /// empty, so the chunk's answer is not the sequential one and must not be used.
    fn run(&self, refs: &[UnresolvedReference], tick: &mut dyn FnMut(usize)) -> Result<ChunkOut, String> {
        let out = resolve_chunk(self.resolver, refs, tick);
        match self.ctx.take_error() {
            Some(err) => Err(err.to_string()),
            None => Ok(out),
        }
    }

    /// `StoreContext::forget_supertypes`: the writer changed these nodes' supertype edges, so this worker's
    /// remembered answers for them are stale.
    fn forget_supertypes(&self, ids: &[String]) {
        self.ctx.forget_supertypes(ids.iter().map(String::as_str));
    }
}
