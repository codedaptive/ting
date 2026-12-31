// codechi:test zit
use queuekit::QueueBackend;
use std::path::Path;
use std::sync::Arc;

use super::queue_test_support::{job, open_queue};
use super::JobKind;

#[test]
fn writes_the_job_claimed_under_a_rising_stamp() {
    let (_dir, clock, mut queue) = open_queue("submit");
    clock.set(5_000);
    let first = queue.submit(job("aa", JobKind::Open, "/r")).unwrap();
    let second = queue.submit(job("bb", JobKind::Recover, "/r")).unwrap();
    assert_eq!((first.as_str(), second.as_str()), ("aa", "bb"));
    assert_eq!(queue.last_stamp, (5_000, 1), "two jobs in one millisecond");
    let rows = queue.kit.backend().in_flight().unwrap();
    let stamps: Vec<(String, i64, i32)> = rows
        .into_iter()
        .map(|row| (row.id.0, row.submitted_at.physical_time, row.submitted_at.logical_count))
        .collect();
    assert_eq!(stamps, [("aa".into(), 5_000, 0), ("bb".into(), 5_000, 1)]);
    assert_eq!(queue.kit.backend().pending_count().unwrap(), 0, "claimed as written");
    assert_eq!(queue.waiting, [job("aa", JobKind::Open, "/r"), job("bb", JobKind::Recover, "/r")]);
}

mod integration {
    use super::*;

    macro_rules! rows {
        ($($name:ident: $kind:expr, $root:expr, $admitted:expr);* $(;)?) => {$ (
            mod $name {
                use super::*;

                #[test]
                fn submit_obeys_lineage_ceiling() {
                    let (_dir, _, mut queue) = open_queue(stringify!($name));
                    queue.depth = Arc::new(|path| {
                        (path == Path::new("/deep") || path == Path::new(crate::MAINTENANCE_ROOT)).then_some(9)
                    });
                    let result = queue.enqueue($kind, $root, None, &[]);
                    assert_eq!(result.is_ok(), $admitted, "{result:?}");
                    assert_eq!(queue.state().waiting.len(), usize::from($admitted));
                    assert_eq!(queue.kit.backend().in_flight().unwrap().len(), usize::from($admitted));
                }
            }
        )*};
    }

    rows!(
        over_ceiling: JobKind::Open, "/deep", false;
        unknown_depth: JobKind::Open, "/unknown", true;
        maintenance: JobKind::MaintainCleanUp, crate::MAINTENANCE_ROOT, true;
    );
}
