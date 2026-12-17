use super::fixtures::*;
use graph_data::{BatchReport, DominantFileResult, GraphCounts, ReplaceReport, StoreBatch};
use crate::{CountReads, EdgeReads, FileReads, FileWrites, NodeReads};
use shared_model::{EdgeKind, FileRecord, Language, Node, NodeKind};
use std::collections::BTreeMap;

/// Check path ordering, health categories, COBOL stems and useful-file ranking.
pub fn file_reads<G: FileReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    assert!(g.all_files().unwrap().is_empty());
    assert_eq!(g.file_by_path("missing").unwrap(), None);
    assert_eq!(g.dominant_file().unwrap(), None);
    let mut files = vec![
        issue("z.RS", &["no_extractor", "fallback_only"]),
        issue("b.rs", &["no_extractor"]),
        issue("large", &["size_exceeded"]),
        issue("a.C", &["fallback_only", "size_exceeded"]),
        issue(".env", &["no_extractor"]),
        issue("bad.rs", &["parse_error", "no_extractor"]),
        issue("big.rs", &["size_exceeded"]),
    ];
    let cobol = Node { kind: NodeKind::File, language: Language::Cobol, ..node("f", "DATA.cpy", "data.cpy") };
    let other = Node { language: Language::Rust, id: "x".into(), ..cobol.clone() };
    g.write_batch(&StoreBatch { files: &files, nodes: &[other, cobol.clone()], ..Default::default() }).unwrap();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(g.all_files().unwrap(), files);
    assert_eq!(g.file_by_path(".env").unwrap().as_ref(), files.first());
    assert_eq!(
        g.file_hashes().unwrap(),
        files.iter().map(|f| (f.path.clone(), f.content_hash.clone())).collect::<Vec<_>>()
    );
    assert_eq!(g.cobol_files_by_stem("data").unwrap(), [cobol]);
    assert!(g.cobol_files_by_stem("dat").unwrap().is_empty());
    assert_eq!(g.failed_parse_count().unwrap(), 1);
    assert_eq!(g.no_extractor_count().unwrap(), 3);
    assert_eq!(g.fallback_only_count().unwrap(), 1);
    assert_eq!(g.no_extractor_counts_by_extension().unwrap(), BTreeMap::from([("rs".into(), 2)]));
    assert_eq!(g.fallback_only_counts_by_extension().unwrap(), BTreeMap::from([("c".into(), 1)]));
    assert_eq!(g.size_exceeded_paths().unwrap(), ["big.rs", "large"]);
    dominant(make());
}

fn dominant<G: FileReads + FileWrites>(g: G) {
    let nodes = [node("a", "A", "core.rs"), node("b", "B", "side.rs"), node("c", "C", "generated.rs")];
    let files = [FileRecord { generated: Some(true), ..file("generated.rs") }];
    let mut edges: Vec<_> = (1..20).map(|i| edge("a", "a", i)).collect();
    edges.extend((1..25).map(|i| edge("c", "c", i)));
    edges.extend([edge("b", "b", 1), edge("b", "a", 1), edge("a", "gone", 2)]);
    g.write_batch(&StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() }).unwrap();
    assert_eq!(g.dominant_file().unwrap(), None);
    g.write_batch(&StoreBatch { edges: &[edge("a", "a", 20)], ..Default::default() }).unwrap();
    assert_eq!(
        g.dominant_file().unwrap(),
        Some(DominantFileResult { file_path: "core.rs".into(), edge_count: 20, next_edge_count: 1 })
    );
}

/// Check skipped rows, duplicate identities, replacement and cascading deletion.
pub fn file_writes<G: FileWrites + NodeReads + FileReads + EdgeReads + CountReads>(make: impl Fn() -> G) {
    let g = make();
    assert_eq!(g.write_batch(&StoreBatch::default()).unwrap(), BatchReport::default());
    let a = node("a", "New", "a.rs");
    let nodes = [
        node("a", "Old", "a.rs"),
        node("", "x", "a.rs"),
        node("x", "", "a.rs"),
        node("y", "y", ""),
        a.clone(),
        node("b", "B", "b.rs"),
    ];
    let edges = [edge("a", "b", 1), edge("b", "a", 1), edge("a", "b", 1)];
    let files = [file("a.rs"), file("b.rs")];
    let report = g
        .write_batch(&StoreBatch { nodes: &nodes, files: &files, edges: &edges, references: &[reference("B")] })
        .unwrap();
    assert_eq!(
        report,
        BatchReport { nodes: 2, nodes_skipped: 4, edges: 2, duplicate_edges: 1, files: 2, references: 1 }
    );
    assert_eq!(g.node_by_id("a").unwrap(), Some(a));
    assert_eq!(g.delete_file_rows("absent").unwrap(), 0);
    let replacement = FileRecord { content_hash: "new".into(), generated: None, size: u64::MAX, ..file("a.rs") };
    let batch = StoreBatch { files: &[replacement], ..Default::default() };
    let replaced = g.replace_file_rows(&["a.rs", "a.rs", "unknown"], &batch).unwrap();
    assert_eq!(replaced.deleted_nodes, 1);
    assert_eq!(replaced.written.files, 1);
    assert!(g.node_by_id("a").unwrap().is_none());
    assert!(g.edges_of_kind(&[]).unwrap().is_empty());
    assert_eq!(g.counts().unwrap(), GraphCounts { nodes: 1, files: 2, ..Default::default() });
    let f = g.file_by_path("a.rs").unwrap().unwrap();
    assert_eq!((f.content_hash.as_str(), f.generated, f.size), ("new", Some(false), i64::MAX as u64));
    assert_eq!(g.delete_file_rows("b.rs").unwrap(), 1);
    assert!(g.file_by_path("b.rs").unwrap().is_none());
    assert_eq!(g.replace_file_rows(&[], &StoreBatch::default()).unwrap(), ReplaceReport::default());
}

/// Check nonempty groups, pending rows and the file-only parse boundary.
pub fn count_reads<G: CountReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    assert_eq!(g.counts().unwrap(), GraphCounts::default());
    assert!(g.parsed_file_counts().unwrap().is_empty());
    let nodes = [node("a", "A", "a.rs"), Node { kind: NodeKind::File, ..node("b", "B", "b.rs") }];
    let files = [file("a.rs"), file("b.rs"), FileRecord { node_count: 2, language: Language::Python, ..file("c.py") }];
    g.write_batch(&StoreBatch {
        nodes: &nodes,
        files: &files,
        edges: &[edge("a", "b", 1)],
        references: &[reference("B")],
    })
    .unwrap();
    assert_eq!(g.counts().unwrap(), GraphCounts { nodes: 2, files: 3, edges: 1, pending_references: 1 });
    assert_eq!(g.node_kind_counts().unwrap(), [(NodeKind::File, 1), (NodeKind::Function, 1)]);
    assert_eq!(g.edge_kind_counts().unwrap(), [(EdgeKind::Calls, 1)]);
    assert_eq!(g.file_language_counts().unwrap(), [(Language::Python, 1), (Language::Rust, 2)]);
    assert_eq!(g.parsed_file_counts().unwrap(), [(Language::Python, 1, 1), (Language::Rust, 2, 1)]);
}
