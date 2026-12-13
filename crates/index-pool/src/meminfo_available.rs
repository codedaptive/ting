/// Available memory in bytes from `/proc/meminfo` text: the `MemAvailable:` line's kB value, the figure libuv's
/// `uv_get_free_memory` (Node's `os.freemem` on Linux) reports. `None` when the line is missing or unreadable.
pub(crate) fn meminfo_available(meminfo: &str) -> Option<u64> {
    let value = meminfo.lines().find_map(|line| line.strip_prefix("MemAvailable:"))?;
    let kibibytes: u64 = value.split_whitespace().next()?.parse().ok()?;
    Some(kibibytes.saturating_mul(1024))
}
