use super::{
    cold_run_tests::{context, reference, run},
    resolve_cold_pooled::resolve_cold_pooled,
    ColdTally,
};
use ::shared::EdgeKind;
#[test]
fn panic_during_prerequisites_fails_without_issuing_more_rounds() {
    let ctx = context(&[]);
    let mut run = run(&ctx);
    run.prereqs = vec![
        reference(1, "Base", EdgeKind::Extends),
        reference(2, "Base", EdgeKind::Extends),
    ];
    run.dependents.push(reference(3, "helper", EdgeKind::Calls));
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let failure = resolve_cold_pooled(
        &run,
        4,
        &mut ColdTally::default(),
        &mut |_| {},
        &|_, _, _| {
            calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            panic!("chunk panic")
        },
    )
    .unwrap_err();
    assert_eq!(failure.reason, "chunk panic");
    assert_eq!(calls.into_inner(), 1);
}
