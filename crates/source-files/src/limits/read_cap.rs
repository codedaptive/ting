pub(crate) fn read_cap(limit: u64) -> u64 {
    limit.saturating_add(1)
}
