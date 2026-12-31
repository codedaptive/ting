// codechi:test zut
use super::estimate_cold_scan_peak_bytes::estimate_cold_scan_peak_bytes;

#[test]
fn zut_estimate_cold_scan_peak_bytes() {
    for (label, files, bytes, expected) in [
        ("empty", 0, 0, 0),
        ("one file", 1, 0, 196_608),
        ("one byte", 0, 1, 6),
        ("Ting scan", 16_819, 316_640_723, 5_206_594_290),
        ("file saturation", usize::MAX, 0, u64::MAX),
        ("byte saturation", 0, u64::MAX, u64::MAX),
        ("sum saturation", 1, 3_074_457_345_618_258_602, u64::MAX),
    ] {
        assert_eq!(estimate_cold_scan_peak_bytes(files, bytes), expected, "{label}");
    }
}
