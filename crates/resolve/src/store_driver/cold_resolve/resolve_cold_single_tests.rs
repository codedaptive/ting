use super::{
    cold_run_tests::{file, reference, run},
    resolve_cold_single::resolve_cold_single,
    ColdTally,
};
use ::resolve_base::context::ColdContext;
use ::shared::{is_declared_test, EdgeKind};
use std::path::Path;
#[test]
fn reports_batches_in_declared_scope_then_restores_it() {
    let mut declared = file("plain.ts");
    declared.test_level = Some("zut".into());
    let ctx = ColdContext::new(Path::new("."), &[], &[declared], &[], &[]);
    let mut run = run(&ctx);
    run.dependents = vec![
        reference(1, "absent", EdgeKind::Calls),
        reference(2, "other", EdgeKind::Calls),
    ];
    let mut reports = Vec::new();
    resolve_cold_single(&run, &mut ColdTally::default(), &mut |n| {
        reports.push((n, is_declared_test("plain.ts")))
    });
    assert_eq!(reports, [(1, true), (2, true)]);
    assert!(!is_declared_test("plain.ts"));
}
