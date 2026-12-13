//! Real extract -> Store -> StoreContext -> resolve checks the two path-claim visibility cases.
//! The loaded test reaches its declaring module's private item (fork :4259); an unclaimed sibling does not.

use crate::support::pending_index::PendingIndex;
use ::resolve_store_driver::resolve_store_references;
use ::resolve_base_store::StoreContext;
use ::shared_model::{Edge, EdgeKind, NodeKind, ReferenceKind, UnresolvedReference, Visibility};

fn fixture() -> PendingIndex {
    let index = PendingIndex::new(&[
        ("src/lib.rs", "pub mod scaling;\n"),
        ("src/scaling.rs", "pub fn scale() {}\nfn private_scale() {}\n#[cfg(test)]\n#[path = \"../tests/unit/scaling_tests.rs\"] mod tests;\n"),
        ("tests/unit/scaling_tests.rs", "use super::*;\n#[test]\nfn check() {\n    super::scale();\n    private_scale();\n}\n"),
        ("tests/unit/other_tests.rs", "use super::*;\n#[test]\nfn check_other() {\n    private_scale();\n}\n"),
    ]);
    std::fs::write(
        index.root.join("Cargo.toml"),
        "[package]\nname = \"path-claim-visibility\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("write the on-disk Cargo manifest");
    let targets = index.store.nodes_by_name("private_scale").unwrap();
    assert_eq!(targets.len(), 1, "one real extracted target: {targets:?}");
    assert_eq!(targets[0].file_path, "src/scaling.rs");
    assert_eq!(targets[0].kind, NodeKind::Function);
    assert_eq!(targets[0].visibility, Some(Visibility::Private));
    index
}

fn pending_call(
    index: &PendingIndex,
    file: &str,
    line: u32,
    caller: &str,
    name: &str,
) -> UnresolvedReference {
    let pending = index.pending_in(file);
    let mut calls: Vec<_> = pending
        .iter()
        .filter(|r| {
            r.line == line
                && r.reference_name == name
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        })
        .cloned()
        .collect();
    assert_eq!(
        calls.len(),
        1,
        "one extracted {file}:{line} call to {name}: {pending:?}"
    );
    let reference = calls.pop().unwrap();
    let from = index
        .store
        .node_by_id(&reference.from_node_id)
        .unwrap()
        .expect("extracted caller");
    assert_eq!(from.file_path, file);
    assert_eq!(from.name, caller);
    assert_eq!(from.kind, NodeKind::Function);
    reference
}

fn resolve(index: &PendingIndex) {
    let ctx = StoreContext::new(&index.store, index.root.clone());
    resolve_store_references(&resolve_store_parallel::store_writer(&index.store), &ctx, None, 1000).expect("resolve extracted references");
    assert!(ctx.errors.take().is_none());
}

fn calls_at(index: &PendingIndex, reference: &UnresolvedReference) -> Vec<Edge> {
    index
        .store
        .edges_out(&reference.from_node_id, &[EdgeKind::Calls])
        .unwrap()
        .into_iter()
        .filter(|e| e.line == Some(reference.line))
        .collect()
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_rust_path_claim_visibility_extract_store_resolve_binds_loaded_private_and_super_calls", || {
        let index = fixture();
        let private = pending_call(
            &index,
            "tests/unit/scaling_tests.rs",
            5,
            "check",
            "private_scale",
        );
        let public = pending_call(
            &index,
            "tests/unit/scaling_tests.rs",
            4,
            "check",
            "super::scale",
        );
        resolve(&index);
        for (reference, name) in [(&private, "private_scale"), (&public, "scale")] {
            let calls = calls_at(&index, reference);
            assert_eq!(calls.len(), 1, "{name}: {calls:?}");
            let target = index
                .store
                .node_by_id(&calls[0].target)
                .unwrap()
                .expect("stored target");
            assert_eq!(
                (target.file_path.as_str(), target.name.as_str()),
                ("src/scaling.rs", name)
            );
            assert_eq!(target.kind, NodeKind::Function);
        }
        let calls = calls_at(&index, &private);
        assert_eq!(
            calls[0]
                .metadata
                .as_ref()
                .and_then(|m| m.get("resolvedBy"))
                .and_then(|v| v.as_str()),
            Some("exact-match"),
            "bare private call uses exact-match: {calls:?}"
        );
    }),
    ("rit_rust_path_claim_visibility_extract_store_resolve_leaves_unloaded_private_call_unbound", || {
        let index = fixture();
        let reference = pending_call(
            &index,
            "tests/unit/other_tests.rs",
            4,
            "check_other",
            "private_scale",
        );
        resolve(&index);
        assert!(
            calls_at(&index, &reference).is_empty(),
            "unclaimed file must not reach the private item"
        );
    }),
];
