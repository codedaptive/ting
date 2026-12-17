use super::fixtures::*;
use crate::{
    EdgeReads, FileWrites, IndexLayer, MetadataWrites, SegmentVocabReads, StatsReads, SyncReads, SynthesisWrites,
};
use graph_data::{SearchTotals, StoreBatch, SynthesisReplaceReport};

/// Check missing metadata, distinct names, and paging within a path set.
pub fn sync_reads<G: SyncReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    assert_eq!(g.metadata("missing").unwrap(), None);
    assert!(g.distinct_node_names().unwrap().is_empty());
    let nodes = [node("a", "Z", "a.rs"), node("b", "A", "b.rs"), node("c", "Z", "c.rs")];
    g.write_batch(&StoreBatch { nodes: &nodes, references: &[reference("hello")], ..Default::default() }).unwrap();
    assert_eq!(g.distinct_node_names().unwrap(), ["A", "Z"]);
    let files = ["a.rs".into(), "a.rs".into()];
    let page = |files: &[String], after, limit, filter| {
        g.pending_references_in_files_after(files, after, limit, filter).unwrap()
    };
    assert!(page(&[], 0, 2, None).is_empty());
    assert!(page(&files, 0, 0, None).is_empty());
    assert!(page(&files, 0, 2, Some(true)).is_empty());
    let rows = page(&files, 0, 2, Some(false));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].reference_name, "hello");
    assert!(page(&files, rows[0].row_id.unwrap(), 2, None).is_empty());
    assert!(!g.was_synthesis_input("a.rs").unwrap());
    assert!(!g.has_synthesized_edges_touching_file("a.rs").unwrap());
}

/// Check replacement and the independence of metadata and graph revisions.
pub fn metadata_writes<G: MetadataWrites + SyncReads + IndexLayer>(make: impl Fn() -> G) {
    let g = make();
    let rev = g.revision().unwrap();
    g.set_metadata("user", "first", 1).unwrap();
    assert_eq!(g.metadata("user").unwrap().as_deref(), Some("first"));
    g.set_metadata("user", "", 2).unwrap();
    assert_eq!(g.metadata("user").unwrap().as_deref(), Some(""));
    assert_eq!(g.revision().unwrap(), rev);
}

/// Check replacement of derived edges and the input file set.
pub fn synthesis_writes<G: SynthesisWrites + FileWrites + SyncReads + EdgeReads>(make: impl Fn() -> G) {
    let g = make();
    let original = edge("a", "b", 1);
    g.write_batch(&StoreBatch {
        nodes: &[node("a", "A", "a.rs")],
        files: &[file("a.rs")],
        edges: &[original.clone()],
        ..Default::default()
    })
    .unwrap();
    let mut derived = edge("b", "a", 2);
    derived.metadata = Some([("synthesizedBy".into(), false.into())].into_iter().collect());
    let report = g.replace_synthesized_edges(&[original.clone(), derived], &["a.rs", "a.rs", "absent"]).unwrap();
    assert_eq!(report, SynthesisReplaceReport { removed_edges: 0, inserted_edges: 1, duplicate_edges: 1, inputs: 1 });
    assert!(g.was_synthesis_input("a.rs").unwrap());
    assert!(!g.was_synthesis_input("absent").unwrap());
    assert!(g.has_synthesized_edges_touching_file("a.rs").unwrap());
    assert_eq!(g.replace_synthesized_edges(&[], &[]).unwrap().removed_edges, 1);
    assert_eq!(g.edges_of_kind(&[]).unwrap(), [original]);
    assert!(!g.has_synthesized_edges_touching_file("a.rs").unwrap());
    assert!(!g.was_synthesis_input("a.rs").unwrap());
}

/// Check exclusive pair ordering, deduplication and limits.
pub fn segment_vocab_reads<G: SegmentVocabReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    let nodes = [node("a", "readFile", "a"), node("b", "readFile", "b")];
    g.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert!(g.name_segment_vocab_after(None, 0).unwrap().is_empty());
    let all = g.name_segment_vocab_after(None, 10).unwrap();
    assert!(all.len() >= 2);
    assert!(all.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(g.name_segment_vocab_after(None, 1).unwrap(), all[..1]);
    assert_eq!(g.name_segment_vocab_after(Some((&all[0].0, &all[0].1)), 10).unwrap(), all[1..]);
}

/// Check document counts with duplicate terms, missing terms and shadowed files.
pub fn stats_reads<G: StatsReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    assert_eq!(g.search_totals(&[]).unwrap(), SearchTotals::default());
    let nodes = [node("a", "alpha", "a.rs"), node("b", "alpha", "b.rs")];
    g.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let totals = g.search_totals(&[]).unwrap();
    assert_eq!(totals.documents, 2);
    assert!(totals.tokens >= 2);
    let hidden = ["a.rs", "a.rs", "missing"];
    assert_eq!(g.search_totals(&hidden).unwrap().documents, 1);
    let terms = g.term_document_counts(&["alpha", "alpha", "absent"], &hidden).unwrap();
    assert_eq!((terms.len(), terms["alpha"], terms["absent"]), (2, 1, 0));
    let prefixes = g.prefix_document_counts(&["", "al", "missing"], &[]).unwrap();
    assert_eq!((prefixes[""], prefixes["al"], prefixes["missing"]), (2, 2, 0));
    assert!(g.term_document_counts(&[], &[]).unwrap().is_empty());
    assert!(g.prefix_document_counts(&[], &[]).unwrap().is_empty());
}
