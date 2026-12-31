use super::ColdPool;
pub(super) enum PoolGuard<'a, 'b> {
    Driver(&'a ColdPool<'b>),
    Worker(&'a ColdPool<'b>),
}
impl Drop for PoolGuard<'_, '_> {
    fn drop(&mut self) {
        match self {
            Self::Driver(pool) => {
                pool.lock().done = true;
                pool.work.notify_all();
            }
            Self::Worker(pool) if std::thread::panicking() => {
                pool.lock().failed = true;
                pool.complete.notify_one();
            }
            Self::Worker(_) => {}
        }
    }
}
