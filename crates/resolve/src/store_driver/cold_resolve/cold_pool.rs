use super::PoolState;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
#[derive(Default)]
pub(super) struct ColdPool<'a> {
    state: Mutex<PoolState<'a>>,
    pub(super) work: Condvar,
    pub(super) complete: Condvar,
}
impl<'a> ColdPool<'a> {
    pub(super) fn lock(&self) -> MutexGuard<'_, PoolState<'a>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
