use std::panic::resume_unwind;
use std::thread::scope;

pub(super) fn run_beside<A, B>(
    beside: impl FnOnce() -> A + Send,
    here: impl FnOnce() -> B,
) -> (A, B)
where
    A: Send,
{
    scope(|s| {
        let handle = s.spawn(beside);
        let here = here();
        let beside = handle.join().unwrap_or_else(|panic| resume_unwind(panic));
        (beside, here)
    })
}
