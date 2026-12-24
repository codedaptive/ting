mod close_failure_guard;
mod fail_close_at;
mod failing_closes;

pub use close_failure_guard::CloseFailureGuard;
pub use fail_close_at::fail_close_at;
pub(crate) use failing_closes::close_fails_at;

#[cfg(test)]
mod fail_close_at_tests;
