pub(super) fn admits_another_cold_build(
    running: usize,
    cores: usize,
    available_memory: u64,
    peak: Option<u64>,
) -> bool {
    running < cores && peak.is_some_and(|peak| available_memory >= peak)
}
