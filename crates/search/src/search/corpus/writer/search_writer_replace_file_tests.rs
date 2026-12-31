// codechi:test zit
use super::search_writer::SearchWriter;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn zut_replace_holds_last_duplicate_in_first_id_order_without_handles() {
    use super::batch_op::BatchOp;
    use crate::search::corpus::search_meta::SearchMeta;
    let mut writer = SearchWriter {
        sidecar: "unused".into(), handles: None,
        batch: Some(SearchMeta::default()), begin_meta: Some(SearchMeta::default()), pending: Vec::new(),
    };
    writer.replace_file("a.ts", &[node("n1", "first", "a.ts"), node("n2", "second", "a.ts"), node("n1", "last", "a.ts")]).unwrap();
    assert!(writer.handles.is_none());
    assert_eq!(writer.pending.len(), 1);
    let BatchOp::Replace { path, nodes } = &writer.pending[0] else { panic!("expected replace") };
    assert_eq!(path, "a.ts");
    assert_eq!(nodes.len(), 2);
    assert_eq!((nodes[0].id.as_str(), nodes[0].name.as_str()), ("n1", "last"));
    assert_eq!((nodes[1].id.as_str(), nodes[1].name.as_str()), ("n2", "second"));
}

#[test]
fn zut_replace_outside_batch_is_refused_without_pending() {
    let mut writer = SearchWriter { sidecar: "unused".into(), handles: None, batch: None, begin_meta: None, pending: Vec::new() };
    assert_eq!(writer.replace_file("a.ts", &[node("n1", "x", "a.ts")]).unwrap_err(), "search sidecar: replace_file outside begin/commit");
    assert!(writer.pending.is_empty());
    assert!(writer.handles.is_none());
}
