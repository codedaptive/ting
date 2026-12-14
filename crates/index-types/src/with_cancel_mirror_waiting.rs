//! `with_cancel_mirror_waiting`: carry a run's stop flag into the extraction cancel token, waiting between checks
//! by a caller's `wait`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};

use extract_base_control::ExtractCancel;

/// Returns `run()`, with `token` set once `flag` is. Without a flag it only runs `run`. With one, a set flag sets
/// the token before `run` starts; while `run` works, a scoped thread checks the flag, setting the token when it sees
/// it set, then waits by calling `wait` with the receiver whose sender is dropped when `run` returns, and checks
/// again; the thread ends when `wait` returns false. After `run` returns the flag is checked a last time. When the
/// OS refuses the thread, only the checks before and after `run` are made. The token is never cleared.
pub(crate) fn with_cancel_mirror_waiting<R>(
    flag: Option<&AtomicBool>,
    token: &ExtractCancel,
    mut wait: impl FnMut(&Receiver<()>) -> bool + Send,
    run: impl FnOnce() -> R,
) -> R {
    let Some(flag) = flag else {
        return run();
    };
    let mirror = || {
        if flag.load(Ordering::SeqCst) {
            token.set();
        }
    };
    mirror();
    let value = std::thread::scope(|scope| {
        let (done, finished) = mpsc::channel::<()>();
        // A refused thread leaves the checks before and after `run`; `run` goes ahead either way.
        let _ = std::thread::Builder::new().name("tessera-index-cancel".into()).spawn_scoped(scope, move || loop {
            if flag.load(Ordering::SeqCst) {
                token.set();
            }
            if !wait(&finished) {
                return;
            }
        });
        let value = run();
        drop(done);
        value
    });
    mirror();
    value
}
