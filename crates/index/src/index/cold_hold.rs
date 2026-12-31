use super::cold_in_memory_fits::cold_in_memory_fits;
use super::estimate_cold_scan_peak_bytes::estimate_cold_scan_peak_bytes;

pub(crate) fn cold_hold(
    eligible: bool,
    files: usize,
    bytes: impl FnOnce() -> u64,
    available: u64,
    reservations: Option<&dyn super::ColdReservations>,
) -> bool {
    eligible && cold_in_memory_fits(estimate_cold_scan_peak_bytes(files, bytes()), available, reservations)
}
