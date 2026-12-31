// codechi:test zit
use super::parallel_resolve_for::parallel_resolve_for;
use crate::PoolMachine;
use ::resolve::store_driver::ParallelResolve;

#[test]
fn zut_scoped_run_disables_parallel_without_reading_machine() {
    assert_eq!(parallel_resolve_for(true, true, Some(4), || panic!("machine called")), None);
}

#[test]
fn zut_kill_switch_disables_parallel_without_reading_machine() {
    assert_eq!(parallel_resolve_for(false, false, None, || panic!("machine called")), None);
}

#[test]
fn zut_explicit_zero_disables_parallel() {
    assert_eq!(parallel_resolve_for(false, true, Some(0), || panic!("machine called")), None);
}

#[test]
fn zut_explicit_one_is_passed_through() {
    assert_eq!(
        parallel_resolve_for(false, true, Some(1), || panic!("machine called")),
        Some(ParallelResolve {
            workers: 1,
            chunk: 500,
            min_refs: 150_000,
        })
    );
}

#[test]
fn zut_explicit_three_is_passed_through_without_reading_machine() {
    assert_eq!(
        parallel_resolve_for(false, true, Some(3), || panic!("machine called")),
        Some(ParallelResolve {
            workers: 3,
            chunk: 500,
            min_refs: 150_000,
        })
    );
}

#[test]
fn zut_automatic_eight_cores_selects_four_workers() {
    assert_eq!(
        parallel_resolve_for(false, true, None, || PoolMachine {
            available_parallelism: 8,
            memory_budget: 68_719_476_736,
            db_size_bytes: 0,
        }),
        Some(ParallelResolve {
            workers: 4,
            chunk: 500,
            min_refs: 150_000,
        })
    );
}

#[test]
fn zut_automatic_two_cores_disables_parallel() {
    assert_eq!(
        parallel_resolve_for(false, true, None, || PoolMachine {
            available_parallelism: 2,
            memory_budget: 68_719_476_736,
            db_size_bytes: 0,
        }),
        None
    );
}
