//! `SystemClock` as a `PoolClock`.

use std::time::Duration;

use crate::pool_clock::PoolClock;
use crate::system_clock::SystemClock;

impl PoolClock for SystemClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }

    /// Never: the pool waits for real.
    fn skip(&self, _d: Duration) -> bool {
        false
    }
}
