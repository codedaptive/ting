use super::estimate_cold_resolve_peak_bytes;
#[test]
fn weighted_peak_saturates() {
    for (files, nodes, edges, refs, expected) in [
        (0, 0, 0, 0, 0),
        (1, 0, 0, 0, 40_000),
        (0, 1, 0, 0, 20_000),
        (0, 0, 1, 0, 1_000),
        (0, 0, 0, 1, 3_000),
        (16_819, 132_838, 150_000, 604_500, 5_293_020_000),
        (usize::MAX, usize::MAX, usize::MAX, usize::MAX, u64::MAX),
    ] {
        assert_eq!(
            estimate_cold_resolve_peak_bytes(files, nodes, edges, refs),
            expected,
            "{files} {nodes} {edges} {refs}"
        );
    }
}
