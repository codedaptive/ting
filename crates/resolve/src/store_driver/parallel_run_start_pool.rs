use super::parallel_run::ParallelRun;
use super::PoolStart;

impl ParallelRun<'_, '_> {
    pub(super) fn start_pool(&mut self, workers: usize) {
        self.pool_start = match (self.start)(workers) {
            Ok(pool) => {
                let workers = pool.workers();
                self.pool = Some(pool);
                PoolStart::Started { workers }
            }
            Err(reason) => PoolStart::Failed { reason },
        };
    }
}
