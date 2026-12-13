//! Real Go extraction -> Store -> StoreContext -> resolver -> stored edges, for the three package-gate
//! cases. Negative answers first prove the stored pending reference.
//! These are the fork's visibility outcomes, not additional Go compiler or confidence/ranking requirements.

use crate::support::pending_index::PendingIndex;
use ::resolve_store_driver::resolve_store_references;
use ::resolve_base_store::StoreContext;
use ::shared_model::{EdgeKind, NodeKind, ReferenceKind};

fn assert_pending(index: &PendingIndex, file: &str, caller: &str, name: &str, kind: EdgeKind) {
    let pending = index.pending_in(file);
    assert!(
        pending.iter().any(|r| {
            r.reference_name == name
                && r.reference_kind == ReferenceKind::Edge(kind)
                && index
                    .store
                    .node_by_id(&r.from_node_id)
                    .unwrap()
                    .is_some_and(|n| n.name == caller)
        }),
        "extraction must store {kind:?} {name} from {caller} in {file}: {pending:?}"
    );
}

fn resolve(index: &PendingIndex) {
    let ctx = StoreContext::new(&index.store, index.root.clone());
    resolve_store_references(&resolve_store_parallel::store_writer(&index.store), &ctx, None, 1000)
        .expect("resolve the actual extracted references");
    assert!(ctx.errors.take().is_none());
}

fn target_files(index: &PendingIndex, caller: &str, name: &str, kind: EdgeKind) -> Vec<String> {
    let callers: Vec<_> = index
        .store
        .nodes_by_name(caller)
        .unwrap()
        .into_iter()
        .filter(|n| n.kind == NodeKind::Function)
        .collect();
    assert_eq!(
        callers.len(),
        1,
        "one extracted caller {caller}: {callers:?}"
    );
    let mut targets: Vec<_> = index
        .store
        .edges_out(&callers[0].id, &[kind])
        .unwrap()
        .into_iter()
        .map(|e| {
            index
                .store
                .node_by_id(&e.target)
                .unwrap()
                .expect("stored target")
        })
        .filter(|n| n.name == name)
        .map(|n| n.file_path)
        .collect();
    targets.sort();
    targets
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_go_extraction_store_and_resolver_keep_only_exported_root_calls_from_a_subdirectory", || {
        let index = PendingIndex::new(&[
            (
                "api.go",
                "package root\nfunc hidden() {}\nfunc Exported() {}\n",
            ),
            (
                "middleware/use.go",
                "package middleware\nfunc use() {\n hidden()\n Exported()\n}\n",
            ),
        ]);
        for name in ["hidden", "Exported"] {
            assert_pending(&index, "middleware/use.go", "use", name, EdgeKind::Calls);
            assert_eq!(
                index.store.nodes_by_name(name).unwrap().len(),
                1,
                "extracted target {name}"
            );
        }
        resolve(&index);
        assert!(target_files(&index, "use", "hidden", EdgeKind::Calls).is_empty());
        assert_eq!(
            target_files(&index, "use", "Exported", EdgeKind::Calls),
            ["api.go"]
        );
    }),
    ("rit_go_extraction_store_and_resolver_require_a_dot_import_between_packages_in_one_directory", || {
        let index = PendingIndex::new(&[
            ("a/api.go", "package a\nfunc hidden() {}\nfunc Exported() {}\n"),
            ("a/plain_test.go", "package a_test\nfunc plain() {\n hidden()\n Exported()\n}\n"),
            ("a/dot_test.go", "package a_test\nimport . \"example.com/app/a\"\nfunc withDot() {\n hidden()\n Exported()\n}\n"),
        ]);
        std::fs::write(
            index.root.join("go.mod"),
            "module example.com/app\n\ngo 1.22\n",
        )
        .expect("write the fixture module manifest, not an indexed source file");
        for name in ["hidden", "Exported"] {
            assert_eq!(
                index.store.nodes_by_name(name).unwrap().len(),
                1,
                "extracted target {name}"
            );
        }
        for (file, caller) in [("a/plain_test.go", "plain"), ("a/dot_test.go", "withDot")] {
            for name in ["hidden", "Exported"] {
                assert_pending(&index, file, caller, name, EdgeKind::Calls);
            }
        }
        resolve(&index);
        for caller in ["plain", "withDot"] {
            assert!(
                target_files(&index, caller, "hidden", EdgeKind::Calls).is_empty(),
                "{caller}"
            );
        }
        assert!(target_files(&index, "plain", "Exported", EdgeKind::Calls).is_empty());
        assert_eq!(
            target_files(&index, "withDot", "Exported", EdgeKind::Calls),
            ["a/api.go"]
        );
    }),
    ("rit_go_extraction_store_and_resolver_bind_an_unexported_type_to_its_own_package", || {
        let index = PendingIndex::new(&[
            (
                "mux.go",
                "package chi\nfunc route(n node) { _ = n }\n",
            ),
            ("tree.go", "package chi\ntype node struct{}\n"),
            (
                "_examples/custom-handler/main.go",
                "package main\ntype node struct{}\n",
            ),
        ]);
        assert_pending(&index, "mux.go", "route", "node", EdgeKind::References);
        let mut declarations: Vec<_> = index
            .store
            .nodes_by_name("node")
            .unwrap()
            .into_iter()
            .filter(|n| n.kind == NodeKind::Struct)
            .map(|n| n.file_path)
            .collect();
        declarations.sort();
        assert_eq!(
            declarations,
            ["_examples/custom-handler/main.go", "tree.go"]
        );
        resolve(&index);
        assert_eq!(
            target_files(&index, "route", "node", EdgeKind::References),
            ["tree.go"]
        );
    }),
];
