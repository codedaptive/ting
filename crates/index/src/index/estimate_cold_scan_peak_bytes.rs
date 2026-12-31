const COLD_PEAK_BYTES_PER_FILE: u64 = 192 * 1024;
const COLD_PEAK_BYTES_PER_SOURCE_BYTE: u64 = 6;

pub(crate) fn estimate_cold_scan_peak_bytes(files: usize, bytes: u64) -> u64 {
    (files as u64)
        .saturating_mul(COLD_PEAK_BYTES_PER_FILE)
        .saturating_add(bytes.saturating_mul(COLD_PEAK_BYTES_PER_SOURCE_BYTE))
}
