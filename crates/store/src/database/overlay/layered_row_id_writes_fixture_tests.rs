use std::collections::BTreeSet;
use std::path::PathBuf;

use shared::{EdgeKind, ReferenceKind, UnresolvedReference};

use super::layered_row_ids::LayeredRowIds;
use crate::database::test_store::{edge, file, node, reference, writer};
use crate::GraphCounts;
use crate::test_dir::TestDir;
use crate::layer_file::{LayerFileReads, OverrideCause, ReferenceOverride};
use crate::{HideCauses, LayeredStore, ReferenceKey, Store, StoreBatch};

/// An edge as the merged view shows it, without its row id: (source, target, kind, line).
pub(super) type EdgeRow = (String, String, String, Option<u32>);

/// What a write changes, without row ids: every edge, and the pending references and the failed ones, each as
/// (from node, name); all sorted.
pub(super) type State = (BTreeSet<EdgeRow>, Vec<(String, String)>, Vec<(String, String)>);

/// The overlay write handle and the plain index, built by the same calls, with the base's path and its counts
/// before the overlay was made.
pub(super) struct Pair {
    pub(super) _dir: TestDir,
    pub(super) handle: Store,
    pub(super) plain: Store,
    pub(super) base_path: PathBuf,
    pub(super) base_counts: GraphCounts,
}

/// The base rows: nodes `a` (a.ts), `b` (b.ts), `g` (g.ts); call edges `a -> b` line 1 (row 1), `g -> b` line 2
/// (row 2), `b -> a` line 3 (row 3); references from `a`: `dup` twice (identical siblings, rows 1 and 2) and `solo`
/// (row 3), and from `g`: `gone` (row 4). The changes over it: g.ts deleted (hiding edge 2 and reference 4); node `n`
/// (n.ts) written with the edge `n -> b` line 4 and the reference `own`; the `solo` key parked. On the handle the
/// overlay holds `own` as its row 1 (layered id `DEPTH_ONE + 1`), `solo`'s copy as its row 2 (answering in place as
/// base id 3) and `n -> b` as its edge 1 (`DEPTH_ONE + 1`); on the plain index the deleted rows' ids are taken again,
/// so `own` is row 4 and `n -> b` edge 4.
pub(super) fn pair(label: &str) -> Pair {
    let (dir, base) = writer(label);
    let plain = Store::open_writer(&dir.join("plain.db")).unwrap();
    for store in [&base, &plain] {
        store
            .write_batch(&StoreBatch {
                nodes: &[node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1), node("g", "g", "g.ts", 1)],
                files: &[file("a.ts", "a"), file("b.ts", "b"), file("g.ts", "g")],
                edges: &[
                    edge("a", "b", EdgeKind::Calls, Some(1)),
                    edge("g", "b", EdgeKind::Calls, Some(2)),
                    edge("b", "a", EdgeKind::Calls, Some(3)),
                ],
                references: &[
                    reference("a", "dup", "a.ts"),
                    reference("a", "dup", "a.ts"),
                    reference("a", "solo", "a.ts"),
                    reference("g", "gone", "g.ts"),
                ],
            })
            .unwrap();
    }
    let base_path = base.path().to_path_buf();
    let base_counts = base.counts().unwrap();
    let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    for store in [&handle, &plain] {
        store.delete_file_rows("g.ts").unwrap();
        store
            .write_batch(&StoreBatch {
                nodes: &[node("n", "n", "n.ts", 1)],
                files: &[file("n.ts", "n")],
                edges: &[edge("n", "b", EdgeKind::Calls, Some(4))],
                references: &[reference("n", "own", "n.ts")],
            })
            .unwrap();
        assert_eq!(store.park_references_by_key(&[ReferenceKey::from(&reference("a", "solo", "a.ts"))], &HideCauses::from([(ReferenceKey::from(&reference("a", "solo", "a.ts")), BTreeSet::from([OverrideCause::Name("solo".into())]))])).unwrap(), 1);
    }
    Pair { _dir: dir, handle, plain, base_path, base_counts }
}

pub(super) fn check_copy_causes(
    label: &str,
    write: impl Fn(&Store, UnresolvedReference, &HideCauses<i64>) -> usize,
) {
    for (case, expected) in [
        ("added", vec!["solo", "next"]),
        ("empty", vec!["solo"]),
        ("missing", vec!["solo"]),
        ("own", vec!["solo"]),
    ] {
        let pair = pair(label);
        let store = &pair.handle;
        let row = if case == "own" {
            store.references_from("n", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().remove(0)
        } else {
            store.failed_references_with_full_name(&["solo"]).unwrap().remove(0).0
        };
        let id = row.row_id.unwrap();
        let causes = match case {
            "missing" => HideCauses::new(),
            "empty" => HideCauses::from([(id, BTreeSet::new())]),
            _ => HideCauses::from([(id, BTreeSet::from([OverrideCause::Name("next".into())]))]),
        };
        assert_eq!(write(store, row, &causes), 1, "{label}: {case}");
        let hidden = ReferenceKey::from(&reference("a", "solo", "a.ts"));
        let causes = expected.into_iter().map(|name| OverrideCause::Name(name.into())).collect();
        assert_eq!(store.reference_overrides().unwrap(), [ReferenceOverride { hidden, causes }], "{label}: {case}");
    }
}

/// An id naming the hidden `gone` reference: on the handle its base row 4, which the tombstone hides; on the plain
/// index, which reuses id 4 for `own`, an id no row has.
pub(super) fn hidden_reference_id(store: &Store) -> i64 {
    if store.layer.is_some() {
        4
    } else {
        998
    }
}

/// The row ids `store`'s `references_from` hands out for the references from `from`, in its order.
pub(super) fn reference_ids(store: &Store, from: &str) -> Vec<i64> {
    let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
    store.references_from(from, &kinds).unwrap().into_iter().filter_map(|reference| reference.row_id).collect()
}

/// The row id `store` hands out for its edge `source -> target` (the merged view's id on a handle).
pub(super) fn edge_id(store: &Store, source: &str, target: &str) -> i64 {
    let ids: &dyn LayeredRowIds = match store.layer.as_deref() {
        Some(layer) => layer,
        None => store,
    };
    let edges = ids.edges_out_of_with_ids(&[source]).unwrap();
    edges.into_iter().find(|(_, edge)| edge.target == target).map(|(id, _)| id).unwrap()
}

/// `store`'s edges, pending references and failed references, without row ids.
pub(super) fn state(store: &Store) -> State {
    let nodes = ["a", "b", "g", "n"];
    let edges = nodes
        .iter()
        .flat_map(|id| store.edges_out(id, &[]).unwrap())
        .map(|row| (row.source, row.target, row.kind.as_str().to_owned(), row.line))
        .collect();
    let named = |rows: Vec<shared::UnresolvedReference>| {
        let mut named: Vec<_> = rows.into_iter().map(|row| (row.from_node_id, row.reference_name)).collect();
        named.sort();
        named
    };
    let pending = named(store.pending_references_after(0, 100, None).unwrap());
    let failed = named(store.failed_references_from_nodes(&nodes, &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap());
    (edges, pending, failed)
}

/// The (from node, name) pairs of a `State`'s reference lists, from literals.
pub(super) fn named(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(from, name)| ((*from).to_owned(), (*name).to_owned())).collect()
}

/// Close the handle and check the base file holds what it held before the overlay was made.
pub(super) fn assert_base_unchanged(pair: Pair, case: &str) {
    let Pair { _dir, handle, base_path, base_counts, .. } = pair;
    handle.close().unwrap();
    let base = Store::open_reader(&base_path).unwrap();
    assert_eq!(base.counts().unwrap(), base_counts, "{case}: base counts");
    assert_eq!(base.edges_out("g", &[]).unwrap(), [edge("g", "b", EdgeKind::Calls, Some(2))], "{case}: base edges");
    assert_eq!(reference_ids(&base, "a"), [1, 2, 3], "{case}: base references");
    assert!(base.failed_references_from_nodes(&["a"], &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().is_empty());
}
