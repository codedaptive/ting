//! `ResolverPool::forget_supertypes`.

use crate::resolver_pool::ResolverPool;

impl ResolverPool<'_> {
    /// Tells every worker to drop its remembered supertype answers for `ids` (`StoreContext::forget_supertypes`), as
    /// the sequential driver does on its own context after writing a batch (`persist_batch`). The queue hands it to
    /// each worker after every chunk that worker takes that was queued before it, and before any chunk queued after
    /// it (`WorkerInbox::recv`): chunks of a batch begun before this call are resolved with the answers remembered
    /// before it, and chunks of a batch begun after it read the answers again. Does nothing once the pool has failed:
    /// failing closes the queue (`fail`), and a closed queue queues no forget.
    /// A worker that has ended never takes it; the next batch with chunks then reports that worker's exit (one with no
    /// chunks returns at once, reading nothing).
    pub fn forget_supertypes(&self, ids: &[String]) {
        self.queue.forget(ids);
    }
}
