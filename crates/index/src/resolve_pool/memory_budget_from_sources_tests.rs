// codechi:test zut
//! Unit tests for the OS-specific memory budget using supplied source text.

use std::cell::Cell;

use super::memory_budget_from_sources::memory_budget_from_sources;

#[test]
fn zut_linux_uses_memavailable_without_a_cgroup() {
    let meminfo = || Some("MemTotal: 9999 kB\nMemAvailable: 1234 kB\n".to_string());
    assert_eq!(memory_budget_from_sources("linux", &meminfo, &|_| None, &|| None), 1_263_616);
}

#[test]
fn zut_linux_uses_the_smaller_of_free_memory_and_cgroup_headroom() {
    let cgroup = |path: &str| match path {
        "/sys/fs/cgroup/memory.max" => Some("3000000".to_string()),
        "/sys/fs/cgroup/memory.current" => Some("1800000".to_string()),
        "/sys/fs/cgroup/memory.stat" => Some("inactive_file 200000\n".to_string()),
        _ => None,
    };
    let ample = || Some("MemAvailable: 2000 kB\n".to_string());
    let scarce = || Some("MemAvailable: 1000 kB\n".to_string());
    assert_eq!(memory_budget_from_sources("linux", &ample, &cgroup, &|| None), 1_400_000);
    assert_eq!(memory_budget_from_sources("linux", &scarce, &cgroup, &|| None), 1_024_000);
}

#[test]
fn zut_macos_uses_available_pages_and_reported_page_size() {
    let vm_stat = || Some(concat!(
        "Mach Virtual Memory Statistics: (page size of 4096 bytes)\n",
        "Pages free: 10.\nPages inactive: 20.\nPages speculative: 3.\nPages purgeable: 2.\n",
    ).to_string());
    assert_eq!(memory_budget_from_sources("macos", &|| None, &|_| None, &vm_stat), 143_360);
}

#[test]
fn zut_unreadable_or_missing_memavailable_gives_zero_on_linux() {
    assert_eq!(memory_budget_from_sources("linux", &|| None, &|_| None, &|| None), 0);
    assert_eq!(
        memory_budget_from_sources("linux", &|| Some("MemTotal: 1234 kB\n".into()), &|_| None, &|| None),
        0,
    );
}

#[test]
fn zut_unreadable_or_zero_pages_gives_zero_on_macos() {
    assert_eq!(memory_budget_from_sources("macos", &|| None, &|_| None, &|| None), 0);
    assert_eq!(
        memory_budget_from_sources("macos", &|| None, &|_| None, &|| Some("Pages free: 0.\n".into())),
        0,
    );
}

#[test]
fn zut_other_os_gives_zero() {
    assert_eq!(
        memory_budget_from_sources(
            "windows",
            &|| Some("MemAvailable: 1234 kB\n".into()),
            &|_| Some("1000".into()),
            &|| Some("Pages free: 10.\n".into()),
        ),
        0,
    );
}

#[test]
fn zut_only_reads_sources_for_the_selected_os() {
    let meminfo_calls = Cell::new(0);
    let cgroup_calls = Cell::new(0);
    let vm_stat_calls = Cell::new(0);
    let meminfo = || { meminfo_calls.set(meminfo_calls.get() + 1); None };
    let cgroup = |_: &str| { cgroup_calls.set(cgroup_calls.get() + 1); None };
    let vm_stat = || { vm_stat_calls.set(vm_stat_calls.get() + 1); None };

    memory_budget_from_sources("linux", &meminfo, &cgroup, &vm_stat);
    assert_eq!(meminfo_calls.get(), 1);
    assert!(cgroup_calls.get() > 0);
    assert_eq!(vm_stat_calls.get(), 0);

    meminfo_calls.set(0);
    cgroup_calls.set(0);
    memory_budget_from_sources("macos", &meminfo, &cgroup, &vm_stat);
    assert_eq!(meminfo_calls.get(), 0);
    assert_eq!(cgroup_calls.get(), 0);
    assert_eq!(vm_stat_calls.get(), 1);

    vm_stat_calls.set(0);
    memory_budget_from_sources("windows", &meminfo, &cgroup, &vm_stat);
    assert_eq!(meminfo_calls.get(), 0);
    assert_eq!(cgroup_calls.get(), 0);
    assert_eq!(vm_stat_calls.get(), 0);
}
