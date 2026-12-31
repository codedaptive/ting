use super::parallel_chunks::ChunkOut;
use super::parallel_run::ParallelRun;
use super::persist_resolved::persist_resolved;
use ::shared::UnresolvedReference;
use ::store::StoreError;

impl ParallelRun<'_, '_> {
    pub(super) fn persist_pooled(
        &mut self,
        batch: &[UnresolvedReference],
        resolved: ChunkOut,
    ) -> Result<Vec<String>, StoreError> {
        if let Some(err) = self.ctx.take_error() {
            return Err(err);
        }
        let ids = persist_resolved(self.store, batch, resolved, &mut self.out)?;
        self.ctx.forget_supertypes(ids.iter().map(String::as_str));
        Ok(ids)
    }
}
