//! `live_holder`: the pid that holds a lock, from its bytes (the fork's `liveHolder`, lock-repair.ts at `4fdda779`).

use ::host_lock::writer::WriterLockInfo;

/// The pid of the live process holding the lock whose bytes are `raw`, or None when the lock is stale. Parsed as the
/// fork's `FileLock.acquire` parses it: the pid is JavaScript's `parseInt(raw.trim(), 10)`, and a lock whose pid is
/// missing, zero, negative or above `u32::MAX` (no process can have it) is stale. Line 2, unmodified, is the owner
/// record: when it decodes as a `WriterLockInfo` and `is_foreign` judges it foreign, the lock is stale whatever its
/// pid; a line that does not decode is no record and the pid decides. Otherwise `is_alive(pid)` decides.
pub fn live_holder(
    raw: &str,
    is_foreign: &dyn Fn(&WriterLockInfo) -> bool,
    is_alive: &dyn Fn(u32) -> bool,
) -> Option<u32> {
    let pid = parse_pid(raw.trim())?;
    if raw.split('\n').nth(1).and_then(owner_record).is_some_and(|record| is_foreign(&record)) {
        return None;
    }
    is_alive(pid).then_some(pid)
}

/// `parseInt(text, 10)` for a pid: an optional sign, then the leading ASCII digits. A negative number is no pid,
/// and a value past `u32` fails to parse, which also covers the fork's `Number.isSafeInteger` bound.
fn parse_pid(text: &str) -> Option<u32> {
    if text.starts_with('-') {
        return None;
    }
    let unsigned = text.strip_prefix('+').unwrap_or(text);
    let end = unsigned.find(|c: char| !c.is_ascii_digit()).unwrap_or(unsigned.len());
    unsigned[..end].parse().ok().filter(|pid| *pid > 0)
}

/// Line 2 as a writer record. The fork's `FileLock` record (`{root, dirId, dbId, pid, pidStart}`) has no `mode`,
/// which `WriterLockInfo` requires and the foreign rule never reads, so an object without one gets an empty `mode`.
fn owner_record(line: &str) -> Option<WriterLockInfo> {
    let mut value: serde_json::Value = serde_json::from_str(line).ok()?;
    if let Some(record) = value.as_object_mut() {
        record.entry("mode").or_insert_with(|| "".into());
    }
    serde_json::from_value(value).ok()
}
