use index_pool::{cgroup_memory_available, memory_budget_from_sources};

fn available(files: &[(&str, &str)]) -> Option<u64> {
    cgroup_memory_available(&|path| files.iter().find(|(name, _)| *name == path).map(|(_, value)| value.to_string()))
}

#[test]
fn zut_v2_max_or_invalid_limit_falls_back_to_v1() {
    for v2 in ["max\n", "invalid", "-1"] {
        assert_eq!(
            available(&[
                ("/sys/fs/cgroup/memory.max", v2),
                ("/sys/fs/cgroup/memory/memory.limit_in_bytes", "1000"),
                ("/sys/fs/cgroup/memory/memory.usage_in_bytes", "700"),
                ("/sys/fs/cgroup/memory/memory.stat", "inactive_file 200\n"),
            ]),
            Some(500)
        );
    }
}

#[test]
fn zut_unreadable_or_missing_memavailable_gives_zero_on_linux() {
    assert_eq!(memory_budget_from_sources("linux", &|| None, &|_| None, &|| None), 0);
    assert_eq!(memory_budget_from_sources("linux", &|| Some("MemTotal: 1234 kB\n".into()), &|_| None, &|| None), 0);
}
