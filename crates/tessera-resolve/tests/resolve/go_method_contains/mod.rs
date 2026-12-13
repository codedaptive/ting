//! Go extraction, synthesis and resolution working together.
//! Covers method ownership, package members and calls through local receivers.
//! Method values through local receivers are covered alongside calls.
//! Every endpoint comes from real Go extraction through the public cold-index pipeline.

use crate::promoted_rits::fixture;
pub(crate) mod go_chain_rest;
pub(crate) mod go_field_chain;
pub(crate) mod go_local_receivers;
pub(crate) mod go_package_function_ref;
pub(crate) mod go_package_qualified;
pub(crate) mod go_stdlib_package_gate;

use fixture::Indexed;
use resolve_synthesis::synthesize_store;
use resolve_base::store_context::StoreContext;
use shared_model::{EdgeKind, Node, NodeKind, Provenance};

fn assert_owner_edge(index: &Indexed, owner: &Node, method: &Node, line: u32) {
    let edges: Vec<_> = index
        .store
        .edges_out(&owner.id, &[EdgeKind::Contains])
        .unwrap()
        .into_iter()
        .filter(|edge| edge.target == method.id)
        .collect();
    assert_eq!(edges.len(), 1, "one owner edge: {edges:?}");
    let edge = &edges[0];
    assert_eq!(edge.source, owner.id);
    assert_eq!(edge.line, Some(line));
    assert_eq!(edge.column, None);
    assert_eq!(edge.provenance, None);
    assert_eq!(
        edge.metadata.as_ref().unwrap(),
        serde_json::json!({"synthesizedBy": "go-method-contains"})
            .as_object()
            .unwrap()
    );
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_go_extract_synthesis_store_keeps_one_cross_file_alias_owner_after_resynthesis", || {
        let index = Indexed::new(
            "rit-go-method-contains-alias",
            &[
                (
                    "pkg/types.go",
                    "package pkg\n\ntype Middlewares []func(int) int\n",
                ),
                (
                    "pkg/handler.go",
                    "package pkg\n\nfunc (m Middlewares) Handler() {}\n",
                ),
            ],
        );
        let owner = index.named("pkg/types.go", "Middlewares");
        let method = index.named("pkg/handler.go", "Handler");
        assert_eq!(owner.kind, NodeKind::TypeAlias);
        assert_eq!(method.kind, NodeKind::Method);
        assert_eq!(method.qualified_name, "Middlewares::Handler");
        assert_eq!(method.start_line, 3);
        assert_owner_edge(&index, &owner, &method, 3);

        synthesize_store(&index.store, &StoreContext::new(&index.store, &index.root)).unwrap();
        assert_owner_edge(&index, &owner, &method, 3);
    }),
    ("rit_go_extract_synthesis_store_attaches_a_method_declared_before_its_struct", || {
        let index = Indexed::new(
            "rit-go-method-contains-before-type",
            &[(
                "pkg/widget.go",
                "package pkg\n\nfunc (x X) Run() {}\n\ntype X struct {}\n",
            )],
        );
        let owner = index.named("pkg/widget.go", "X");
        let method = index.named("pkg/widget.go", "Run");
        assert_eq!(owner.kind, NodeKind::Struct);
        assert_eq!(owner.start_line, 5);
        assert_eq!(method.kind, NodeKind::Method);
        assert_eq!(method.qualified_name, "X::Run");
        assert_eq!(method.start_line, 3);
        assert_owner_edge(&index, &owner, &method, 3);
    }),
    ("rit_go_extract_staged_synthesis_store_exposes_cross_file_methods_to_interface_dispatch", || {
        let index = Indexed::new(
            "rit-go-method-contains-staged-interface",
            &[
                (
                    "pkg/types.go",
                    "package pkg\n\ntype Worker interface {\n    Work()\n}\n\ntype Concrete struct {\n    Worker\n}\n",
                ),
                ("pkg/work.go", "package pkg\n\nfunc (c Concrete) Work() {}\n"),
            ],
        );
        let interface = index.named("pkg/types.go", "Worker");
        let base = index.named("pkg/types.go", "Work");
        let concrete = index.named("pkg/types.go", "Concrete");
        let implementation = index.named("pkg/work.go", "Work");
        assert_eq!(interface.kind, NodeKind::Interface);
        assert_eq!(base.kind, NodeKind::Method);
        assert_eq!(base.qualified_name, "Worker::Work");
        assert_eq!(concrete.kind, NodeKind::Struct);
        assert_eq!(implementation.qualified_name, "Concrete::Work");
        assert_eq!(implementation.start_line, 3);
        assert_owner_edge(&index, &concrete, &implementation, 3);

        let parents = index
            .store
            .edges_out(&concrete.id, &[EdgeKind::Implements])
            .unwrap();
        assert_eq!(
            parents.len(),
            1,
            "the extracted embedding resolves: {parents:?}"
        );
        assert_eq!(parents[0].target, interface.id);
        let calls = index.store.edges_out(&base.id, &[EdgeKind::Calls]).unwrap();
        assert_eq!(
            calls.len(),
            1,
            "the later interface pass sees the staged owner edge: {calls:?}"
        );
        assert_eq!(calls[0].target, implementation.id);
        assert_eq!(calls[0].line, Some(4));
        assert_eq!(calls[0].column, None);
        assert_eq!(calls[0].provenance, Some(Provenance::Heuristic));
        assert_eq!(
            calls[0].metadata.as_ref().unwrap(),
            serde_json::json!({
                "synthesizedBy": "interface-impl",
                "via": "Work",
                "registeredAt": "pkg/work.go:3"
            })
            .as_object()
            .unwrap()
        );
    }),
    ("rit_go_extract_synthesis_store_does_not_attach_another_directorys_namesake", || {
        let index = Indexed::new(
            "rit-go-method-contains-directory",
            &[
                ("pkg/types.go", "package pkg\n\ntype Widget struct {}\n"),
                ("pkg/work.go", "package pkg\n\nfunc (w Widget) Work() {}\n"),
                ("other/types.go", "package other\n\ntype Widget struct {}\n"),
            ],
        );
        let owner = index.named("pkg/types.go", "Widget");
        let other = index.named("other/types.go", "Widget");
        let method = index.named("pkg/work.go", "Work");
        assert_eq!(owner.kind, NodeKind::Struct);
        assert_eq!(other.kind, NodeKind::Struct);
        assert_ne!(owner.id, other.id);
        assert_eq!(method.kind, NodeKind::Method);
        assert_eq!(method.qualified_name, "Widget::Work");
        assert_owner_edge(&index, &owner, &method, 3);
        let wrong = index
            .store
            .edges_out(&other.id, &[EdgeKind::Contains])
            .unwrap();
        assert!(
            wrong.iter().all(|edge| edge.target != method.id),
            "wrong directory owner: {wrong:?}"
        );
    }),
];
