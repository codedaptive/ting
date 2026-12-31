use std::collections::{BTreeMap, BTreeSet};

use persistence_kit::TypedValue;
use shared::{Edge, EdgeKind};

use crate::database::test_store::{edge, file, node, reference, writer};
use crate::test_dir::TestDir;
use crate::layer_file::OverrideCause;
use crate::{HideCauses, LayeredStore, ReferenceKey, ReferenceWrites, StoreBatch, StoreError};

/// The layered id of a depth-1 layer's own row 0: `1 << 40`.
pub(super) const DEPTH_ONE: i64 = 1_099_511_627_776;

/// `edges` sorted by row id, for edge lists whose order is unspecified.
pub(super) fn by_id(mut edges: Vec<(i64, Edge)>) -> Vec<(i64, Edge)> {
    edges.sort_by_key(|(id, _)| *id);
    edges
}

/// A base holding nodes `a` (a.ts), `b` (b.ts) and `g` (g.ts); call edges `a -> b` line 1 (row 1), `g -> b` line 2
/// (row 2) and `b -> a` line 3 (row 3); references from `a` to `util.get` (row 1) and `util.put` (row 2), and from
/// `g` to `gone.ref` (row 3). An overlay over it that:
/// - tombstones g.ts, hiding base edge 2 and base reference 3;
/// - holds node `n` (n.ts), call edges `n -> b` line 4 (its row 1) and `b -> a` line 3 (its row 2, base row 3's key),
///   and the reference from `n` to `own.ref` (its row 1);
/// - parks the `util.get` key, which copies base reference 1 as its row 2, answering in place as base id 1.
pub(super) fn fixture(label: &str) -> (TestDir, LayeredStore) {
    let (dir, base) = writer(label);
    base.write_batch(&StoreBatch {
        nodes: &[node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1), node("g", "g", "g.ts", 1)],
        files: &[file("a.ts", "a"), file("b.ts", "b"), file("g.ts", "g")],
        edges: &[
            edge("a", "b", EdgeKind::Calls, Some(1)),
            edge("g", "b", EdgeKind::Calls, Some(2)),
            edge("b", "a", EdgeKind::Calls, Some(3)),
        ],
        references: &[reference("a", "util.get", "a.ts"), reference("a", "util.put", "a.ts"), reference("g", "gone.ref", "g.ts")],
    })
    .unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    layer
        .overlay
        .write_batch(&StoreBatch {
            nodes: &[node("n", "n", "n.ts", 1)],
            files: &[file("n.ts", "n")],
            edges: &[edge("n", "b", EdgeKind::Calls, Some(4)), edge("b", "a", EdgeKind::Calls, Some(3))],
            references: &[reference("n", "own.ref", "n.ts")],
        })
        .unwrap();
    layer
        .overlay
        .write_transaction(|rows| {
            let path = BTreeMap::from([("path".into(), TypedValue::Text("g.ts".into()))]);
            rows.insert("path_tombstones", path).map_err(StoreError::Kit)?;
            Ok(())
        })
        .unwrap();
    let parked = ReferenceKey::from(&reference("a", "util.get", "a.ts"));
    assert_eq!(ReferenceWrites::park_references_by_key(&layer, &[parked.clone()], &HideCauses::from([(parked, BTreeSet::from([OverrideCause::Name("util.get".into())]))])).unwrap(), 1);
    (dir, layer)
}
