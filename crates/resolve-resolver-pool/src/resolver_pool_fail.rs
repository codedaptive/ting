//! `ResolverPool::fail`.

use crate::pool_failed::PoolFailed;
use crate::resolver_pool::ResolverPool;

impl ResolverPool<'_> {
    /// Marks the pool failed for good, closes its queue so the workers take no more chunks, and gives the failure.
    pub(crate) fn fail(&self, reason: String) -> PoolFailed {
        self.failed.set(true);
        self.queue.close();
        PoolFailed { reason }
    }
}
