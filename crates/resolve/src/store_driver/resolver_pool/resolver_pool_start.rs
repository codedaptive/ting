use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::thread::Scope;

use super::store_worker::store_worker;
use super::ResolverPool;
use ::resolve_base::store_context::ContextReads;
use ::store::StoreError;

impl<'scope> ResolverPool<'scope> {
    pub(crate) fn start<'env, S, O>(
        scope: &'scope Scope<'scope, 'env>,
        open: O,
        root: &Path,
        workers: usize,
        tests: Arc<HashSet<String>>,
    ) -> Result<Self, String>
    where
        O: Fn() -> Result<S, StoreError> + Send + Sync + Clone + 'scope,
        S: ContextReads,
    {
        let root = root.to_path_buf();
        Self::start_with(scope, workers, move |worker, inbox, outbox| {
            store_worker(worker, &open, &root, inbox, outbox, &tests)
        })
    }
}
