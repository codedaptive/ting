use super::COLD_BUILD_SLOTS;

pub(crate) fn cold_in_memory_fits(estimate: u64, available: u64) -> bool {
    estimate <= available / COLD_BUILD_SLOTS as u64
}
