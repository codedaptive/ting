use super::{ChunkOut, PoolFailed, ResolverPool};
use ::shared::UnresolvedReference;
use std::ops::ControlFlow;

impl ResolverPool<'_> {
    pub(crate) fn resolve_batch(
        &self,
        chunks: Vec<Vec<UnresolvedReference>>,
        tick: &mut dyn FnMut(usize) -> ControlFlow<()>,
    ) -> Result<ControlFlow<(), ChunkOut>, PoolFailed> {
        self.finish_batch(self.begin_batch(chunks)?, tick)
    }
}
