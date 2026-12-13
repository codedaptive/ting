//! `ResolverPool`'s drop: no worker outlives the pool.

use crate::resolver_pool::ResolverPool;

impl Drop for ResolverPool<'_> {
    /// Closes the queue, so each worker finishes the chunk it is resolving and then ends its loop, dropping the chunks
    /// still queued, then joins every thread. A worker's panic was already reported as its `Exited`; it is not raised
    /// again here, and joining it here keeps the scope from raising it either.
    fn drop(&mut self) {
        self.queue.close();
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}
