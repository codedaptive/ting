use super::{
    cold_run_tests::{file, reference, run},
    resolve_cold_pooled::resolve_cold_pooled,
    ChunkOut, ColdTally,
};
use ::resolve_base::context::ColdContext;
use ::shared::{is_declared_test, EdgeKind};
use std::{
    path::Path,
    sync::{Barrier, Mutex},
};
#[test]
fn every_worker_sees_declared_test_files() {
    let mut declared = file("plain.ts");
    declared.test_level = Some("zut".into());
    let ctx = ColdContext::new(Path::new("."), &[], &[declared], &[], &[]);
    let mut run = run(&ctx);
    run.dependents = (1..=2000)
        .map(|id| reference(id, "helper", EdgeKind::Calls))
        .collect();
    let workers = Barrier::new(4);
    let observed = Mutex::new(Vec::new());
    resolve_cold_pooled(
        &run,
        4,
        &mut ColdTally::default(),
        &mut |_| {},
        &|_, _, _| {
            workers.wait();
            observed.lock().unwrap().push(is_declared_test("plain.ts"));
            ChunkOut::default()
        },
    )
    .unwrap();
    assert_eq!(observed.into_inner().unwrap(), [true, true, true, true]);
}
