// codechi:test zut
use super::pool_up_front::pool_up_front;
use super::ParallelResolve;

#[test]
fn pool_up_front_requires_workers_threshold_and_nonempty_scope() {
    let files = [String::from("a.ts")];
    let scope = Some(files.as_slice());
    for (workers, min_refs, total, files, expected) in [
        (2, 150_000, 3, scope, false),
        (2, 150_000, 150_000, scope, true),
        (1, 150_000, 150_000, scope, false),
        (2, 0, 0, Some(&[]), false),
        (2, 0, 0, None, true),
    ] {
        let options = ParallelResolve {
            workers,
            min_refs,
            ..Default::default()
        };
        assert_eq!(pool_up_front(options, total, files), expected, "{options:?} {total} {files:?}");
    }
}
