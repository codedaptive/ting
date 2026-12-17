use super::fixtures::*;
use crate::{CountReads, FailedReferencesBase, FileWrites, ReferenceReads, ReferenceWrites};
use graph_data::{EdgeKey, ReferenceKey, StoreBatch};
use shared_model::{EdgeKind, Language, UnresolvedReference};
use std::collections::BTreeSet;

/// Check ordering, prerequisite pages and the join between parked rows and symbols.
pub fn reference_reads<G: ReferenceReads + ReferenceWrites + FileWrites>(make: impl Fn() -> G) {
    let g = make();
    let call = reference("z.run");
    let import = UnresolvedReference { reference_kind: EdgeKind::Imports.into(), ..reference("pkg") };
    let refs = [call.clone(), import.clone()];
    let from = node("a", "A", "a.rs");
    g.write_batch(&StoreBatch { nodes: &[from.clone()], references: &refs, ..Default::default() }).unwrap();
    assert!(g.references_from("a", &[]).unwrap().is_empty());
    let page = g.pending_references_after(0, 1, None).unwrap();
    assert_eq!(page.len(), 1);
    let id = page[0].row_id.unwrap();
    assert!(id > 0 && id != 999);
    assert_eq!(page[0].reference_name, "z.run");
    let next = g.pending_references_after(id, 2, None).unwrap();
    assert_eq!(next.len(), 1);
    assert_eq!(g.pending_references_after(0, 2, Some(true)).unwrap(), next);
    assert_eq!(g.pending_references_after(0, 2, Some(false)).unwrap(), page);
    assert!(g.pending_references_after(0, 0, None).unwrap().is_empty());
    assert_eq!(
        g.references_from("a", &[call.reference_kind, import.reference_kind]).unwrap(),
        [next[0].clone(), page[0].clone()]
    );
    assert!(g.failed_references_named(&["run"]).unwrap().is_empty());
    g.park_references_by_key(&[ReferenceKey::from(&call)]).unwrap();
    assert_eq!(g.failed_references_named(&["run"]).unwrap(), [(page[0].clone(), from)]);
    assert!(g.failed_references_named(&[]).unwrap().is_empty());
    assert!(g.failed_references_from_nodes(&[], &[call.reference_kind]).unwrap().is_empty());
    assert!(g.failed_references_from_nodes(&["a"], &[]).unwrap().is_empty());
    assert_eq!(g.failed_references_from_nodes(&["a"], &[call.reference_kind]).unwrap(), page);
    assert_eq!(g.pending_references_after(0, 2, None).unwrap(), next);
}

/// Check key multiplicity, retry limits, language filters and rebind.
pub fn reference_writes<G: ReferenceWrites + FileWrites + CountReads>(make: impl Fn() -> G) {
    let g = make();
    let r = reference("pkg.run");
    let e = edge("a", "b", 2);
    let keys = [ReferenceKey::from(&r)];
    assert_eq!(g.park_references_by_key(&keys).unwrap(), 0);
    g.write_batch(&StoreBatch { edges: &[e.clone()], references: &[r.clone(), r.clone()], ..Default::default() })
        .unwrap();
    assert_eq!(g.park_references_by_key(&keys).unwrap(), 2);
    assert_eq!(g.counts().unwrap().pending_references, 0);
    assert_eq!(g.requeue_parked_references(Some(&[])).unwrap(), 0);
    assert_eq!(g.requeue_parked_references(Some(&["run"])).unwrap(), 2);
    assert_eq!(g.requeue_parked_references(None).unwrap(), 0);
    g.park_references_by_key(&keys).unwrap();
    let lang = |l, parts: Option<&[&str]>| g.requeue_parked_references_by_language(l, parts).unwrap();
    assert_eq!(lang(Language::Python, None).0, 0);
    assert_eq!(lang(Language::Rust, Some(&[])).0, 0);
    assert_eq!(lang(Language::Rust, Some(&["pk"])).0, 0);
    assert_eq!(lang(Language::Rust, Some(&["pkg"])), (2, BTreeSet::from(["a.rs".into()])));
    g.park_references_by_key(&keys).unwrap();
    assert_eq!(g.requeue_retryable_parked_references(&[], 2, 2).unwrap(), 0);
    assert_eq!(g.requeue_retryable_parked_references(&["run"], 1, 2).unwrap(), 0);
    assert_eq!(g.requeue_retryable_parked_references(&["run"], 2, 2).unwrap(), 2);
    assert_eq!(g.delete_references_by_key(&keys).unwrap(), 2);
    assert_eq!(g.delete_references_by_key(&keys).unwrap(), 0);
    assert_eq!(g.replace_edges_by_key_with_references(&[EdgeKey::from(&e)], &[r]).unwrap(), 1);
    let counts = g.counts().unwrap();
    assert_eq!((counts.edges, counts.pending_references), (0, 1));
}

/// Check failed references without requiring a live source node.
pub fn failed_references_base<G: FailedReferencesBase + FileWrites + ReferenceWrites>(make: impl Fn() -> G) {
    let g = make();
    let r = reference("pkg.run");
    g.write_batch(&StoreBatch { references: &[r.clone()], ..Default::default() }).unwrap();
    assert!(g.failed_references_by_tail_unpaired(&["run"]).unwrap().is_empty());
    g.park_references_by_key(&[ReferenceKey::from(&r)]).unwrap();
    let rows = g.failed_references_by_tail_unpaired(&["run", "run"]).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].reference_name, "pkg.run");
    assert_eq!(g.failed_references_by_full_name_unpaired(&["pkg.run"]).unwrap(), rows);
    assert!(g.failed_references_by_full_name_unpaired(&["run"]).unwrap().is_empty());
    assert!(g.failed_references_by_tail_unpaired(&[]).unwrap().is_empty());
}
