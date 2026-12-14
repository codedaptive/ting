use super::*;

/// The `pid` field of the JSON lock file at `file`, if the file exists and holds one.
pub(super) fn pid_in(file: &Path) -> Option<i32> {
    let lock: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    i32::try_from(lock["pid"].as_i64()?).ok()
}

/// Polls `probe` every 20 ms until it gives a value, or `None` at the hang guard.
pub(super) fn wait_for<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + HANG_GUARD;
    loop {
        if let Some(found) = probe() {
            return Some(found);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
