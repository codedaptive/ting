// codechi:test zut
use super::parallel_resolve::ParallelResolve;

#[test]
fn defaults_match_the_parallel_contract() {
    let options = ParallelResolve::default();
    assert_eq!((options.workers, options.chunk, options.min_refs), (4, 500, 150_000));
}
