use super::ColdResolveFailed;
use std::thread::ScopedJoinHandle;
pub(super) fn join_workers<T>(
    handles: Vec<ScopedJoinHandle<'_, T>>,
) -> Result<Vec<T>, ColdResolveFailed> {
    let mut results = Vec::with_capacity(handles.len());
    let mut failure = None;
    for handle in handles {
        match handle.join() {
            Ok(value) => results.push(value),
            Err(payload) => {
                let reason = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_else(|| "worker panicked".into());
                failure.get_or_insert(ColdResolveFailed { reason });
            }
        }
    }
    failure.map_or(Ok(results), Err)
}
