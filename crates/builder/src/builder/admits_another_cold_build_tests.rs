use super::admits_another_cold_build::admits_another_cold_build;

#[test]
fn requires_a_spare_core_and_enough_memory_for_a_measured_peak() {
    for (running, cores, available, peak, allowed) in [
        (1, 2, 100, None, false),
        (2, 2, 100, Some(80), false),
        (1, 2, 79, Some(80), false),
        (1, 2, 80, Some(80), true),
        (2, 3, 100, Some(80), true),
        (1, 2, 0, Some(0), true),
    ] {
        assert_eq!(
            admits_another_cold_build(running, cores, available, peak),
            allowed,
            "running={running}, cores={cores}, available={available}, peak={peak:?}"
        );
    }
}
