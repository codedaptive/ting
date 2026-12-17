use super::fixtures::*;
use crate::{
    CatalogReads, FailedParseCountAt, FileWrites, IndexLayer, LayerDepth, LayerStamps, LayeredRowIds,
    ReferenceReads,
};
use graph_data::StoreBatch;
use std::collections::BTreeMap;

/// Check that commits, content changes and file times are distinct.
pub fn index_layer<G: IndexLayer + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    let layer = g.layer_id();
    assert!(!layer.path().as_os_str().is_empty());
    let rev = g.revision().unwrap();
    let content = g.content_revision().unwrap();
    assert_eq!(g.last_indexed_at().unwrap(), None);
    g.write_batch(&StoreBatch::default()).unwrap();
    assert!(g.revision().unwrap() > rev);
    assert_eq!(g.content_revision().unwrap(), content);
    let mut older = file("b.rs");
    older.indexed_at = 9;
    g.write_batch(&StoreBatch { files: &[file("a.rs"), older], ..Default::default() }).unwrap();
    assert!(g.content_revision().unwrap() > content);
    assert_eq!(g.last_indexed_at().unwrap(), Some(123));
    assert_eq!(g.layer_id(), layer);
}

/// The depth counts the layers below this one.
pub fn layer_depth<G: LayerDepth + LayerStamps>(make: impl Fn() -> G) {
    let g = make();
    assert_eq!(g.layer_depth() as usize + 1, g.layer_stamps().unwrap().len());
}

/// The first stamp describes the current writer. Its base remains unchanged.
pub fn layer_stamps<G: LayerStamps + IndexLayer + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    let before = g.layer_stamps().unwrap();
    assert_eq!(before[0].1.layer, g.layer_id());
    assert_eq!(before[0].0, g.revision().unwrap());
    assert!(!before[0].2);
    g.write_batch(&StoreBatch { files: &[file("a")], ..Default::default() }).unwrap();
    let after = g.layer_stamps().unwrap();
    assert!(after[0].0 > before[0].0);
    assert_eq!(after[1..], before[1..]);
}

/// Check that point lookups accept exactly the ids returned by the scans.
pub fn layered_row_ids<G: LayeredRowIds + CatalogReads + FileWrites + ReferenceReads>(make: impl Fn() -> G) {
    let g = make();
    assert_eq!(g.edge_by_row_id(0).unwrap(), None);
    assert_eq!(g.reference_by_row_id(0).unwrap(), None);
    assert!(g.edges_into_with_ids(&[]).unwrap().is_empty());
    assert!(g.edges_out_of_with_ids(&[]).unwrap().is_empty());
    assert!(g.node_row_ids(&[]).unwrap().is_empty());
    let e = edge("a", "b", 3);
    g.write_batch(&StoreBatch {
        nodes: &[node("a", "A", "a.rs")],
        edges: &[e.clone()],
        references: &[reference("B")],
        ..Default::default()
    })
    .unwrap();
    let rows = g.edges_into_with_ids(&["b", "b"]).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(g.edges_out_of_with_ids(&["a"]).unwrap(), rows);
    assert_eq!(g.edge_by_row_id(rows[0].0).unwrap(), Some(e));
    let r = g.pending_references_after(0, 1, None).unwrap().pop().unwrap();
    assert_eq!(g.reference_by_row_id(r.row_id.unwrap()).unwrap(), Some(r));
    let id = g.node_catalog_after(0, 1).unwrap()[0].row_id;
    assert_eq!(g.node_row_ids(&["a", "a", "missing"]).unwrap(), [(id, "a".into())]);
}

/// Repeated paths contribute once. Missing paths and empty lists contribute nothing.
pub fn failed_parse_count_at<G: FailedParseCountAt + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    let files = [
        issue("a.C", &["no_extractor"]),
        issue("b.RS", &["fallback_only"]),
        issue("bad", &["parse_error"]),
        issue("other", &["parse_error"]),
    ];
    g.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
    for (paths, count) in [(&[][..], 0), (&["a.C", "b.RS", "a.C", "bad", "bad", "b.RS", "missing"][..], 1)] {
        assert_eq!(g.failed_parse_count_at(paths).unwrap(), count);
        assert_eq!(g.no_extractor_count_at(paths).unwrap(), count);
        assert_eq!(g.fallback_only_count_at(paths).unwrap(), count);
        let counts = |ext: &str| if count == 0 { BTreeMap::new() } else { BTreeMap::from([(ext.to_owned(), count)]) };
        assert_eq!(g.no_extractor_counts_by_extension_at(paths).unwrap(), counts("c"));
        assert_eq!(g.fallback_only_counts_by_extension_at(paths).unwrap(), counts("rs"));
    }
}

/// A shared reader sees a committed write through the composite interface.
pub fn index_read<G: crate::IndexRead + FileWrites + Send + Sync>(make: impl Fn() -> G) {
    let g = make();
    let reader: &(dyn crate::IndexRead + Send + Sync) = &g;
    let other = make();
    assert_ne!(reader.layer_id(), other.layer_id());
    g.write_batch(&StoreBatch { files: &[file("shared.rs")], ..Default::default() }).unwrap();
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                assert_eq!(reader.counts().unwrap().files, 1);
                assert_eq!(reader.file_by_path("shared.rs").unwrap(), Some(file("shared.rs")));
            })
            .join()
            .unwrap();
    });
    assert_eq!(other.counts().unwrap().files, 0);
}
