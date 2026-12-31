// codechi:test zit
use super::search_writer::SearchWriter;

#[test]
fn zut_remove_holds_one_operation_without_handles() {
    use super::batch_op::BatchOp;
    use crate::search::corpus::search_meta::SearchMeta;
    let mut writer = SearchWriter {
        sidecar: "unused".into(), handles: None,
        batch: Some(SearchMeta::default()), begin_meta: Some(SearchMeta::default()), pending: Vec::new(),
    };
    writer.remove_file("a.ts").unwrap();
    assert!(writer.handles.is_none());
    assert_eq!(writer.pending.len(), 1);
    let BatchOp::Remove { path } = &writer.pending[0] else { panic!("expected remove") };
    assert_eq!(path, "a.ts");
}

#[test]
fn zut_remove_outside_batch_is_refused_without_pending() {
    let mut writer = SearchWriter { sidecar: "unused".into(), handles: None, batch: None, begin_meta: None, pending: Vec::new() };
    assert_eq!(writer.remove_file("a.ts").unwrap_err(), "search sidecar: remove_file outside begin/commit");
    assert!(writer.pending.is_empty());
    assert!(writer.handles.is_none());
}
