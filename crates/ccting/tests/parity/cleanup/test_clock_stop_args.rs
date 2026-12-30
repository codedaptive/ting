use super::clock::clock;

pub(super) fn test_clock_stop_args() -> [String; 4] {
    [
        "fork".to_string(),
        "stop".to_string(),
        "--test-clock".to_string(),
        clock("snapshot_diag_clock.mjs").display().to_string(),
    ]
}
