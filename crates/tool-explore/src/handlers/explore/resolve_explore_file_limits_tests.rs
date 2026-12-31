// codechi:test zut
use super::resolve_explore_file_limits::resolve_explore_file_limits;
use serde_json::json;

#[test]
fn fractions_keep_the_raw_number_and_use_each_operations_own_bound() {
    for (raw, pins, allocated) in [(1.5, 2, 1), (2.5, 3, 2), (19.9, 20, 19), (2.0, 2, 2)] {
        let args = json!({"maxFiles":raw});
        let limits = resolve_explore_file_limits(args.as_object().unwrap(), 4).unwrap();
        assert_eq!(limits.raw, raw);
        assert_eq!(limits.pin_cap, pins);
        assert_eq!(limits.allocation_cap, allocated);
    }
}

#[test]
fn defaults_and_clamps_remain_integer_limits() {
    for (value, expected) in [
        (json!(null), 4),
        (json!(0), 4),
        (json!(-3), 1),
        (json!(99), 20),
    ] {
        let args = json!({"maxFiles":value});
        let limits = resolve_explore_file_limits(args.as_object().unwrap(), 4).unwrap();
        assert_eq!(limits.pin_cap, expected);
        assert_eq!(limits.allocation_cap, expected);
    }
}
