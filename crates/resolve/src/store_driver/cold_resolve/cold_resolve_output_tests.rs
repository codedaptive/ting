use super::{cold_run_tests::context, resolve_cold_in_memory};
#[test]
fn empty_input_has_no_output_or_progress() {
    let out = resolve_cold_in_memory(&context(&[]), &[], 4, 1, &mut |_| panic!("empty progress"))
        .unwrap();
    assert_eq!(out.resolution.stats.total, 0);
    assert!(out.resolved_edges.is_empty());
    assert!(out.failed_refs.is_empty());
}
