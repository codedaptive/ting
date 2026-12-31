use super::super::parallel_chunks::resolve_chunk;
use super::chunk_runner::ChunkRunner;
use super::ChunkOut;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::{ContextReads, StoreContext};
use ::shared::UnresolvedReference;
use ::store::Store;

pub(super) struct StoreChunkRunner<'r, 's, S = Store> {
    pub(super) ctx: &'r StoreContext<'s, S>,
    pub(super) resolver: &'r ReferenceResolver<'r>,
}

impl<S: ContextReads> ChunkRunner for StoreChunkRunner<'_, '_, S> {
    fn run(&self, refs: &[UnresolvedReference], tick: &mut dyn FnMut(usize)) -> Result<ChunkOut, String> {
        let out = resolve_chunk(self.resolver, refs, tick);
        match self.ctx.take_error() {
            Some(err) => Err(err.to_string()),
            None => Ok(out),
        }
    }

    fn forget_supertypes(&self, ids: &[String]) {
        self.ctx.forget_supertypes(ids.iter().map(String::as_str));
    }
}
