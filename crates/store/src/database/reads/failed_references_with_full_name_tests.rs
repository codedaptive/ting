// codechi:test rit
use shared::{EdgeKind, Language, ReferenceKind};
use crate::database::test_store::{node, reference, writer};
use crate::database::{Store, StoreBatch};
use crate::test_dir::TestDir;
use crate::HideCauses;

fn parked(label: &str, names: &[&str]) -> (TestDir, Store) {
    let (dir, store) = writer(label);
    let refs: Vec<_> = names.iter().zip(1_u32..).map(|(name, line)| {
        let mut row = reference("a", name, "a.ts");
        row.line = line;
        row
    }).collect();
    store.write_batch(&StoreBatch {
        nodes: &[node("a", "source", "a.ts", 1)],
        references: &refs,
        ..Default::default()
    }).unwrap();
    let pending = store.pending_references_after(0, 100, None).unwrap();
    assert_eq!(store.park_references(&pending, &HideCauses::new()).unwrap(), names.len());
    (dir, store)
}

mod integration {
    use super::*;

    #[test]
    fn zit_full_name_matches_exactly_without_duplicate_rows() {
        let (_dir, store) = parked("full-name-exact", &["pkg.alpha", "other.alpha", "pkg.alphabet"]);
        let rows = store.failed_references_with_full_name(&["pkg.alpha", "pkg.alpha"]).unwrap();
        assert_eq!(rows.iter().map(|(r, n)| (r.reference_name.as_str(), n.id.as_str())).collect::<Vec<_>>(), [("pkg.alpha", "a")]);
    }

    #[test]
    fn zit_full_name_matches_complete_objc_selector() {
        let (_dir, store) = parked("full-name-selector", &["doThing:with:", "doThing:", "another:selector:"]);
        let rows = store.failed_references_with_full_name(&["doThing:with:"]).unwrap();
        assert_eq!(rows.iter().map(|(r, _)| r.reference_name.as_str()).collect::<Vec<_>>(), ["doThing:with:"]);
    }

    #[test]
    fn zit_full_name_matches_complete_dotted_nix_path() {
        let (_dir, store) = parked("full-name-nix", &["pkgs.foo.bar", "pkgs.baz.bar"]);
        let rows = store.failed_references_with_full_name(&["pkgs.foo.bar"]).unwrap();
        assert_eq!(rows.iter().map(|(r, _)| r.reference_name.as_str()).collect::<Vec<_>>(), ["pkgs.foo.bar"]);
    }

    #[test]
    fn zit_full_name_empty_names_returns_empty() {
        let (_dir, store) = parked("full-name-empty", &["pkg.alpha"]);
        assert!(store.failed_references_with_full_name(&[]).unwrap().is_empty());
    }

    #[test]
    fn zit_full_name_omits_reference_without_stored_from_node() {
        let (_dir, store) = writer("full-name-orphan");
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "source", "a.ts", 1)],
            references: &[reference("missing", "pkg.alpha", "missing.ts"), reference("a", "pkg.alpha", "a.ts")],
            ..Default::default()
        }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&pending, &HideCauses::new()).unwrap(), 2);
        let rows = store.failed_references_with_full_name(&["pkg.alpha"]).unwrap();
        assert_eq!(rows.iter().map(|(r, n)| (r.from_node_id.as_str(), n.id.as_str())).collect::<Vec<_>>(), [("a", "a")]);
    }

    #[test]
    fn zit_full_name_orders_by_name_then_row_id() {
        let (_dir, store) = parked("full-name-order", &["pkg.zeta", "pkg.alpha", "pkg.alpha", "pkg.beta"]);
        let rows = store.failed_references_with_full_name(&["pkg.zeta", "pkg.beta", "pkg.alpha"]).unwrap();
        assert_eq!(rows.iter().map(|(r, _)| (r.reference_name.as_str(), r.line)).collect::<Vec<_>>(), [("pkg.alpha", 2), ("pkg.alpha", 3), ("pkg.beta", 4), ("pkg.zeta", 1)]);
        assert!(rows[0].0.row_id.unwrap() < rows[1].0.row_id.unwrap());
    }

    #[test]
    fn zit_full_name_excludes_matching_pending_reference() {
        let (_dir, store) = writer("full-name-pending");
        let mut failed = reference("a", "pkg.alpha", "a.ts");
        failed.line = 10;
        let mut pending = reference("a", "pkg.alpha", "a.ts");
        pending.line = 20;
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "source", "a.ts", 1)],
            references: &[failed, pending],
            ..Default::default()
        }).unwrap();
        let refs = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&refs[..1], &HideCauses::new()).unwrap(), 1);
        let rows = store.failed_references_with_full_name(&["pkg.alpha"]).unwrap();
        assert_eq!(rows.iter().map(|(r, _)| r.line).collect::<Vec<_>>(), [10]);
    }

    #[test]
    fn zit_full_name_includes_different_kinds_and_languages() {
        let (_dir, store) = writer("full-name-kinds");
        let mut python = reference("a", "pkg.alpha", "a.py");
        python.language = Some(Language::Python);
        python.reference_kind = ReferenceKind::Edge(EdgeKind::Implements);
        python.line = 2;
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "source", "a.ts", 1)],
            references: &[reference("a", "pkg.alpha", "a.ts"), python],
            ..Default::default()
        }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&pending, &HideCauses::new()).unwrap(), 2);
        let rows = store.failed_references_with_full_name(&["pkg.alpha"]).unwrap();
        assert_eq!(rows.iter().map(|(r, _)| (r.line, r.language, r.reference_kind)).collect::<Vec<_>>(), [(1, Some(Language::Typescript), ReferenceKind::Edge(EdgeKind::Calls)), (2, Some(Language::Python), ReferenceKind::Edge(EdgeKind::Implements))]);
    }
}
