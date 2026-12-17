use graph_api::{FileReads, IndexLayer};
use graph_data::GraphError;
use graph_memory::MemoryGraph;
use index_extract::{extract_one, flush_bundles, with_bundle_batch, write_bundles};
use source_memory::MemorySource;

#[test]
fn batch_write() {
    let graph = MemoryGraph::default();
    let mut files = MemorySource::default();
    let mut buffer = vec![];
    let mut count = 0;
    let mut result = index_data::IndexResult::<()>::new(2, 0.0);
    with_bundle_batch(&[], |batch| assert!(batch.files.is_empty()));
    flush_bundles(&mut buffer, &mut |_| panic!(), &mut result, &mut count, &mut |_| panic!()).unwrap();
    for path in ["b.rs", "a.rs"] {
        files.insert(path, "test", 1);
        buffer.push(extract_one(&files, "".as_ref(), path, &Default::default(), 9, |_, _, _| Default::default(), |_, _, _| Ok(Default::default())));
    }
    with_bundle_batch(&buffer[..1], |batch| {
        assert!(std::ptr::eq(&batch.files[0], buffer[0].record.as_ref().unwrap()));
    });
    let failed = flush_bundles(&mut buffer, &mut |_| Err(GraphError::ReadOnly), &mut result, &mut count, &mut |_| panic!());
    assert_eq!(failed, Err(GraphError::ReadOnly));
    assert_eq!((buffer.len(), count), (2, 0));
    let mut reports = Vec::new();
    flush_bundles(&mut buffer, &mut |items| {
        with_bundle_batch(items, |batch| assert_eq!(batch.files[0].path, "b.rs"));
        write_bundles(&graph, items)
    }, &mut result, &mut count, &mut |p| reports.push((p.current, p.total))).unwrap();
    assert_eq!(graph.all_files().unwrap().len(), 2);
    assert_eq!(graph.revision().unwrap(), 1);
    assert_eq!((buffer.len(), count), (0, 2));
    assert_eq!(reports, [(2, 2)]);
}
