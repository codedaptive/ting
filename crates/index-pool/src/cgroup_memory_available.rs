/// cgroup v1 reports "no limit" as a huge sentinel near the page counter's maximum; a limit at or past 2^60 bytes is
/// treated as none.
const V1_UNLIMITED: u64 = 1 << 60;

/// Headroom in bytes under the cgroup memory limit, v2 then v1, or `None` when there is no limit or it cannot be
/// read (the fork's `cgroupMemoryAvailable`, over `read`, which returns a file's text or `None`). Reclaimable page
/// cache (`inactive_file`) is credited back: the limit's usage counts it, but the kernel reclaims it on demand, and
/// after a bulk parse it holds the database's own pages (the working-set convention `docker stats` uses).
pub(crate) fn cgroup_memory_available(read: &dyn Fn(&str) -> Option<String>) -> Option<u64> {
    if let Some(limit) = read_bytes(read, "/sys/fs/cgroup/memory.max") {
        let current = read_bytes(read, "/sys/fs/cgroup/memory.current").unwrap_or(0);
        return Some(headroom(limit, current, inactive_file(read, "/sys/fs/cgroup/memory.stat")));
    }
    let limit = read_bytes(read, "/sys/fs/cgroup/memory/memory.limit_in_bytes").filter(|limit| *limit < V1_UNLIMITED)?;
    let usage = read_bytes(read, "/sys/fs/cgroup/memory/memory.usage_in_bytes").unwrap_or(0);
    Some(headroom(limit, usage, inactive_file(read, "/sys/fs/cgroup/memory/memory.stat")))
}

fn headroom(limit: u64, usage: u64, reclaimable: u64) -> u64 {
    limit.saturating_sub(usage.saturating_sub(reclaimable))
}

/// A cgroup value file read as JavaScript's `parseInt` reads it: trimmed, an optional sign, then the leading decimal
/// digits. `None` when it is missing, has no digits (so `max`), is negative, or overflows `u64`.
fn read_bytes(read: &dyn Fn(&str) -> Option<String>, path: &str) -> Option<u64> {
    let text = read(path)?;
    let trimmed = text.trim();
    let (negative, unsigned) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    let digits = &unsigned[..unsigned.find(|c: char| !c.is_ascii_digit()).unwrap_or(unsigned.len())];
    let value: u64 = digits.parse().ok()?;
    (!negative || value == 0).then_some(value)
}

/// The value of the first line that is exactly `inactive_file <digits>` in a memory.stat file; 0 when there is none.
fn inactive_file(read: &dyn Fn(&str) -> Option<String>, path: &str) -> u64 {
    read(path)
        .and_then(|stat| {
            stat.lines().find_map(|line| {
                let digits = line.strip_prefix("inactive_file ")?;
                Some(digits).filter(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))?.parse().ok()
            })
        })
        .unwrap_or(0)
}
