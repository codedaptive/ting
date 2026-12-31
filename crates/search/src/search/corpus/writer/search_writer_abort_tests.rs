// codechi:test zit
use super::search_writer::SearchWriter;

#[test]
fn zut_abort_clears_batch_without_handles() {
    use super::batch_op::BatchOp;
    use crate::search::corpus::search_meta::SearchMeta;
    let mut writer = SearchWriter {
        sidecar: "unused".into(), handles: None,
        batch: Some(SearchMeta::default()), begin_meta: Some(SearchMeta::default()),
        pending: vec![BatchOp::Remove { path: "a.ts".into() }],
    };
    writer.abort_batch();
    assert!(writer.batch.is_none());
    assert!(writer.begin_meta.is_none());
    assert!(writer.pending.is_empty());
    assert!(writer.handles.is_none());
}
