// codechi:test zit
use std::cell::Cell;

use super::effective_resolve_workers::effective_resolve_workers;
use super::pool_machine::PoolMachine;

#[test]
fn zut_disabling_parallel_resolution_skips_machine_even_with_an_override() {
    for workers in [None, Some(0), Some(3)] {
        assert_eq!(effective_resolve_workers(false, workers, || panic!("machine called")), None);
    }
}

#[test]
fn zut_explicit_zero_disables_pool_without_reading_machine() {
    assert_eq!(effective_resolve_workers(true, Some(0), || panic!("machine called")), None);
}

#[test]
fn zut_explicit_positive_count_is_clamped_and_skips_machine() {
    for (workers, expected) in [(1, Some(1)), (3, Some(3)), (16, Some(16)), (40, Some(16))] {
        assert_eq!(effective_resolve_workers(true, Some(workers), || panic!("machine called")), expected);
    }
}

#[test]
fn zut_explicit_count_ignores_each_machine_parallelism() {
    for available_parallelism in [1, 2, 3, 8] {
        let calls = Cell::new(0);
        let result = effective_resolve_workers(true, Some(3), || {
            calls.set(calls.get() + 1);
            PoolMachine { available_parallelism, memory_budget: 0, db_size_bytes: 0 }
        });
        assert_eq!(result, Some(3), "parallelism {available_parallelism}");
        assert_eq!(calls.get(), 0, "parallelism {available_parallelism}");
    }
}

#[test]
fn zut_automatic_count_reads_machine_once_and_respects_parallelism() {
    for (available_parallelism, expected) in [(1, None), (2, None), (3, Some(2)), (8, Some(4))] {
        let calls = Cell::new(0);
        let result = effective_resolve_workers(true, None, || {
            calls.set(calls.get() + 1);
            PoolMachine { available_parallelism, memory_budget: 68_719_476_736, db_size_bytes: 0 }
        });
        assert_eq!(result, expected, "parallelism {available_parallelism}");
        assert_eq!(calls.get(), 1, "parallelism {available_parallelism}");
    }
}
