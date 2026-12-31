use super::{
    cold_run_tests::{context, reference, run},
    resolve_cold_pooled::resolve_cold_pooled,
    ChunkOut, ColdTally,
};
use ::shared::EdgeKind;
use std::sync::Mutex;
#[test]
fn a_fresh_cursor_for_each_batch_then_one_dependent_round() {
    let ctx = context(&[]);
    let mut run = run(&ctx);
    run.prereqs = (1..=3)
        .map(|id| reference(id, "Base", EdgeKind::Extends))
        .collect();
    run.dependents = (4..=504)
        .map(|id| reference(id, "helper", EdgeKind::Calls))
        .collect();
    let chunks = Mutex::new(Vec::new());
    resolve_cold_pooled(
        &run,
        4,
        &mut ColdTally::default(),
        &mut |_| {},
        &|_, refs, _| {
            chunks.lock().unwrap().push((refs[0].line, refs.len()));
            ChunkOut::default()
        },
    )
    .unwrap();
    let mut chunks = chunks.into_inner().unwrap();
    chunks.sort_unstable();
    assert_eq!(
        chunks,
        [
            (1, 1),
            (2, 1),
            (3, 1),
            (4, 100),
            (104, 100),
            (204, 100),
            (304, 100),
            (404, 100),
            (504, 1)
        ]
    );
}
