// codechi:test zut
use super::memory_budget::memory_budget;

#[test]
fn zut_cgroup_takes_precedence_and_is_bounded_by_free_memory() {
    assert_eq!(memory_budget(100, Some(60), Some(200)), 60);
    assert_eq!(memory_budget(100, Some(150), Some(200)), 100);
    assert_eq!(memory_budget(100, Some(0), Some(200)), 0);
}

#[test]
fn zut_without_cgroup_darwin_can_raise_but_not_lower_free_memory() {
    assert_eq!(memory_budget(100, None, None), 100);
    assert_eq!(memory_budget(100, None, Some(150)), 150);
    assert_eq!(memory_budget(100, None, Some(60)), 100);
}
