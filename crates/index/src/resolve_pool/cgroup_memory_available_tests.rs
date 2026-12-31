// codechi:test zut
use super::cgroup_memory_available::cgroup_memory_available;

fn available(files: &[(&str, &str)]) -> Option<u64> {
    cgroup_memory_available(&|path| files.iter().find(|(name, _)| *name == path).map(|(_, value)| value.to_string()))
}

#[test]
fn zut_v2_credits_only_the_line_anchored_inactive_file_value() {
    assert_eq!(available(&[
        ("/sys/fs/cgroup/memory.max", " 1000\n"),
        ("/sys/fs/cgroup/memory.current", "700\n"),
        ("/sys/fs/cgroup/memory.stat", "other 7\ninactive_file 200\nactive_file 300\n"),
    ]), Some(500));
    assert_eq!(available(&[
        ("/sys/fs/cgroup/memory.max", "1000"),
        ("/sys/fs/cgroup/memory.current", "700"),
        ("/sys/fs/cgroup/memory.stat", "prefix_inactive_file 200\ninactive_file 123 extra\n"),
    ]), Some(300));
}

#[test]
fn zut_v2_defaults_missing_or_invalid_current_and_stat_to_zero() {
    assert_eq!(available(&[("/sys/fs/cgroup/memory.max", "1000")]), Some(1000));
    assert_eq!(available(&[
        ("/sys/fs/cgroup/memory.max", "1000"),
        ("/sys/fs/cgroup/memory.current", "-1"),
    ]), Some(1000));
}

#[test]
fn zut_value_files_accept_trimmed_decimal_prefixes() {
    assert_eq!(available(&[
        ("/sys/fs/cgroup/memory.max", " 1000bytes \n"),
        ("/sys/fs/cgroup/memory.current", " 200 trailing"),
    ]), Some(800));
}

#[test]
fn zut_v2_max_or_invalid_limit_falls_back_to_v1() {
    for v2 in ["max\n", "invalid", "-1"] {
        assert_eq!(available(&[
            ("/sys/fs/cgroup/memory.max", v2),
            ("/sys/fs/cgroup/memory/memory.limit_in_bytes", "1000"),
            ("/sys/fs/cgroup/memory/memory.usage_in_bytes", "700"),
            ("/sys/fs/cgroup/memory/memory.stat", "inactive_file 200\n"),
        ]), Some(500));
    }
}

#[test]
fn zut_v2_takes_precedence_over_v1() {
    assert_eq!(available(&[
        ("/sys/fs/cgroup/memory.max", "1000"),
        ("/sys/fs/cgroup/memory.current", "400"),
        ("/sys/fs/cgroup/memory/memory.limit_in_bytes", "50"),
    ]), Some(600));
}

#[test]
fn zut_v1_unlimited_sentinel_and_missing_files_have_no_limit() {
    assert_eq!(available(&[("/sys/fs/cgroup/memory/memory.limit_in_bytes", "9223372036854771712")]), None);
    assert_eq!(available(&[("/sys/fs/cgroup/memory/memory.limit_in_bytes", "1152921504606846976")]), None);
    assert_eq!(available(&[]), None);
}

#[test]
fn zut_v1_missing_usage_and_stat_default_to_zero() {
    assert_eq!(available(&[("/sys/fs/cgroup/memory/memory.limit_in_bytes", "1000")]), Some(1000));
}

#[test]
fn zut_working_set_and_remaining_headroom_saturate_at_zero() {
    assert_eq!(available(&[
        ("/sys/fs/cgroup/memory.max", "1000"),
        ("/sys/fs/cgroup/memory.current", "200"),
        ("/sys/fs/cgroup/memory.stat", "inactive_file 300\n"),
    ]), Some(1000));
    assert_eq!(available(&[
        ("/sys/fs/cgroup/memory.max", "1000"),
        ("/sys/fs/cgroup/memory.current", "1500"),
        ("/sys/fs/cgroup/memory.stat", "inactive_file 100\n"),
    ]), Some(0));
}
