//! Test-only: a writer store holding references of several nodes, kinds, names and statuses.

use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;
use crate::database::test_store::reference;
use crate::database::test_store::writer;
use crate::database::Store;
use crate::database::StoreBatch;
use crate::HideCauses;
use crate::test_dir::TestDir;

/// A writer holding eight references, each on the line given here (rows written in this order):
/// 1 `a1 -> zeta` calls, 2 `a1 -> Base` extends, 3 `a1 -> alpha` calls (then parked as failed), 4 `a2 -> alpha`
/// calls, 5 `a1 -> alpha` implements, 6 `a1 -> fn` function_ref, 7 `b1 -> Iface` implements, 8 `a1 -> alpha` calls.
pub(super) fn with_references(label: &str) -> (TestDir, Store) {
    let (dir, store) = writer(label);
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    let implements = ReferenceKind::Edge(EdgeKind::Implements);
    let rows = [
        ("a1", "zeta", calls),
        ("a1", "Base", ReferenceKind::Edge(EdgeKind::Extends)),
        ("a1", "alpha", calls),
        ("a2", "alpha", calls),
        ("a1", "alpha", implements),
        ("a1", "fn", ReferenceKind::FunctionRef),
        ("b1", "Iface", implements),
        ("a1", "alpha", calls),
    ];
    let references: Vec<UnresolvedReference> = rows
        .iter()
        .zip(1..)
        .map(|(&(from, name, kind), line)| UnresolvedReference {
            reference_kind: kind,
            line,
            ..reference(from, name, "a.ts")
        })
        .collect();
    store
        .write_batch(&StoreBatch {
            references: &references,
            ..StoreBatch::default()
        })
        .expect("write references");
    let third = store
        .pending_references_after(0, 3, None)
        .expect("read")
        .pop()
        .expect("third reference");
    assert_eq!(store.park_references(&[third], &HideCauses::new()).expect("park"), 1);
    (dir, store)
}
