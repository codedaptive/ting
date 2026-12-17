use graph_data::GraphError;
use tool_support_lookup::unlinked_reference_sites;

#[test]
fn unlinked_empty_names_succeed_when_store_reads_fail() {
    let mut reads = 0;
    let mut failed = |_: &[&str]| {
        reads += 1;
        Err(GraphError::ReadOnly)
    };
    assert_eq!(unlinked_reference_sites(&mut failed, &[]).unwrap(), vec![]);
    assert_eq!(unlinked_reference_sites(&mut failed, &["x"]), Err(GraphError::ReadOnly));
    assert_eq!(reads, 1);
}
