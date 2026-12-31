// codechi:test rit
use super::failed_refs_over::failed_refs_over;
use super::fake_reads_tests::{ids, node, reference, Reads};
use crate::orphans::FailedRef;
use shared::EdgeKind;

#[test]
fn a_reference_with_no_file_takes_its_from_nodes_path_and_no_language_is_empty() {
    let mut bare = reference("src", "pkg::run/2", EdgeKind::Calls, None);
    bare.language = None;
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs")], failed: vec![bare], ..Default::default() };
    assert_eq!(failed_refs_over(&reads, &ids(&["run"])).unwrap(), vec![
        FailedRef { name_tail:"run".into(), reference_name:"pkg::run/2".into(), reference_kind:"calls".into(), language:"".into(), path:"caller.rs".into(), line:14, from_node:"src".into(), from_path:"caller.rs".into(), from_start:10, from_end:20, from_start_column:2, from_end_column:9 },
    ]);
}

#[test]
fn an_empty_file_path_falls_back_and_a_given_one_is_kept() {
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs")], failed: vec![reference("src", "run", EdgeKind::Calls, Some("")), reference("src", "run", EdgeKind::Calls, Some("use.rs"))], ..Default::default() };
    let got = failed_refs_over(&reads, &ids(&["run"])).unwrap();
    assert_eq!(got.iter().map(|r| (r.path.as_str(), r.from_path.as_str())).collect::<Vec<_>>(), vec![("caller.rs", "caller.rs"), ("use.rs", "caller.rs")]);
}

#[test]
fn no_names_read_nothing() {
    let reads = Reads::default();
    assert_eq!(failed_refs_over(&reads, &[]).unwrap(), vec![]);
    assert_eq!(reads.calls.get(), 0);
}
