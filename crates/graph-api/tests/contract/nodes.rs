use super::fixtures::*;
use graph_data::{CatalogNode, NameSubstringMatch, NameSubstringOptions, StoreBatch};
use crate::{CatalogReads, FileWrites, NodeReads};
use shared_model::{Language, Node, NodeKind};

/// Check exact lookups, set membership, ordering, case and name patterns.
pub fn node_reads<G: NodeReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    assert_eq!(g.node_by_id("a").unwrap(), None);
    let a = node("a", "Run", "a.rs");
    let b = Node { start_line: 2, ..node("b", "Run", "a.rs") };
    let c = Node { kind: NodeKind::Class, language: Language::Python, ..node("c", "run", "b.py") };
    let d = node("d", "Re_Run", "z.rs");
    let e = node("e", "Résumé", "z.rs");
    let nodes = [d.clone(), b.clone(), c.clone(), a.clone(), e.clone()];
    g.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    assert_eq!(g.node_by_id("a").unwrap().as_ref(), Some(&a));
    assert!(g.nodes_by_ids(&[]).unwrap().is_empty());
    assert_eq!(g.nodes_by_ids(&["a", "missing", "a"]).unwrap(), [a.clone()]);
    assert_eq!(g.nodes_by_file("a.rs").unwrap(), [a.clone(), b.clone()]);
    assert!(g.nodes_by_file("A.rs").unwrap().is_empty());
    assert_eq!(g.nodes_by_name("Run").unwrap(), [a.clone(), b.clone()]);
    assert!(g.nodes_by_name("RUN").unwrap().is_empty());
    assert_eq!(g.nodes_by_qualified_name("a.rs::Run").unwrap(), [a.clone(), b.clone()]);
    assert!(g.nodes_by_qualified_name("Run").unwrap().is_empty());
    assert_eq!(g.nodes_by_lower_name("RUN").unwrap(), [a.clone(), b.clone(), c.clone()]);
    assert!(g.nodes_by_lower_name("RÉSUMÉ").unwrap().is_empty());
    assert_eq!(g.nodes_by_kind(NodeKind::Class).unwrap(), [c.clone()]);
    assert!(g.nodes_by_kind(NodeKind::File).unwrap().is_empty());
    assert_eq!(g.nodes_by_name_prefix("Re_", 5).unwrap(), [d.clone()]);
    assert_eq!(g.nodes_by_name_prefix("", 1).unwrap(), [d.clone()]);
    assert!(g.nodes_by_name_prefix("R", 0).unwrap().is_empty());
    assert!(g.nodes_by_name_prefix("re_", 1).unwrap().is_empty());
    let mut options = NameSubstringOptions { limit: -1, ..Default::default() };
    let hits = g.nodes_by_name_substring("r_n", &options).unwrap();
    assert_eq!(hits.len(), 4);
    assert!(hits.iter().all(|h| h.score == 1.0));
    assert_eq!(hits.last().unwrap().node, d);
    options.exclude_prefix = true;
    assert_eq!(g.nodes_by_name_substring("Run", &options).unwrap()[0].node, d);
    options.exclude_prefix = false;
    options.languages = vec![Language::Python];
    options.kinds = vec![NodeKind::Function];
    assert!(g.nodes_by_name_substring("r%n", &options).unwrap().is_empty());
    options.kinds.push(NodeKind::Class);
    assert_eq!(g.nodes_by_name_substring("r%n", &options).unwrap(), [NameSubstringMatch { node: c, score: 1.0 }]);
    options.limit = 0;
    assert!(g.nodes_by_name_substring("", &options).unwrap().is_empty());
}

/// Check exclusive keyset paging and the identity of an updated row.
pub fn catalog_reads<G: CatalogReads + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    assert!(g.node_catalog_after(0, 5).unwrap().is_empty());
    let mut a = node("z", "First", "z.rs");
    let b = node("a", "Last", "a.rs");
    g.write_batch(&StoreBatch { nodes: &[a.clone(), b], ..Default::default() }).unwrap();
    assert!(g.node_catalog_after(0, 0).unwrap().is_empty());
    let first = g.node_catalog_after(0, 1).unwrap();
    assert_eq!(first.len(), 1);
    let id = first[0].row_id;
    assert!(id > 0);
    assert_eq!(
        first[0],
        CatalogNode {
            row_id: id,
            id: a.id.clone(),
            name: a.name.clone(),
            qualified_name: a.qualified_name.clone(),
            file_path: a.file_path.clone(),
            kind: a.kind,
            language: a.language
        }
    );
    let next = g.node_catalog_after(id, 5).unwrap();
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].id, "a");
    assert!(next[0].row_id > id);
    assert!(g.node_catalog_after(next[0].row_id, 1).unwrap().is_empty());
    a.name = "Updated".into();
    g.write_batch(&StoreBatch { nodes: &[a], ..Default::default() }).unwrap();
    let updated = g.node_catalog_after(0, 1).unwrap();
    assert_eq!((updated[0].row_id, updated[0].name.as_str()), (id, "Updated"));
}
