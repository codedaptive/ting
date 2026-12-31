// codechi:test rit
//! `resolve_one` for the shapes the import strategy must not link: an untyped member chain and a call on a call result.

use ::resolve_base::driver::ImportStrategy;
use super::ReferenceResolver;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// An import strategy that resolves everything to `target`, and says whether the file imports the root as a namespace.
struct ToTarget {
    target: &'static str,
    namespace: bool,
}

impl ImportStrategy for ToTarget {
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        _: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(r, self.target, 0.9, ResolvedBy::Import))
    }
    fn admits(&self, _: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        true
    }
    fn binds_namespace(&self, _: &UnresolvedRef, _: &str, _: &dyn ResolutionContext) -> bool {
        self.namespace
    }
}

fn of_kind(id: &str, kind: NodeKind, name: &str) -> Node {
    node(
        id,
        kind,
        name,
        &format!("a/s.ts::{name}"),
        "a/s.ts",
        Language::Typescript,
        1,
    )
}

fn pick(name: &str, nodes: Vec<Node>, imports: &ToTarget) -> Option<(String, ResolvedBy)> {
    let ctx = context_of(nodes);
    let r = uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        "a/main.ts",
        Language::Typescript,
        5,
    );
    ReferenceResolver::new(&ctx)
        .with_imports(imports)
        .resolve_one(&r)
        .map(|m| (m.target_node_id, m.resolved_by))
}

#[test]
fn a_member_chain_from_an_imported_binding_does_not_link_the_binding() {
    let store = of_kind("store", NodeKind::Constant, "store");
    let imports = ToTarget {
        target: "store",
        namespace: false,
    };
    assert_eq!(pick("store.config.get", vec![store], &imports), None);
}

#[test]
fn a_member_chain_through_a_namespace_import_links_a_callable_or_value_only() {
    let imports = ToTarget {
        target: "t",
        namespace: true,
    };
    let callable = of_kind("t", NodeKind::Function, "number");
    assert_eq!(
        pick("z.coerce.number", vec![callable], &imports),
        Some(("t".into(), ResolvedBy::Import))
    );
    let interface = of_kind("t", NodeKind::Interface, "number");
    assert_eq!(pick("z.coerce.number", vec![interface], &imports), None);
}

#[test]
fn a_call_on_a_call_result_is_left_to_name_matching() {
    let imports = ToTarget {
        target: "store",
        namespace: false,
    };
    let nodes = vec![
        of_kind("store", NodeKind::Constant, "useStore"),
        of_kind("reset", NodeKind::Method, "reset"),
    ];
    let got = pick("useStore.getState().reset", nodes, &imports);
    // Whatever name matching finds, it is not the imported store constant.
    assert_ne!(got.map(|(id, _)| id), Some("store".to_string()));
}

#[test]
fn a_two_name_member_call_still_goes_through_the_import() {
    let imports = ToTarget {
        target: "store",
        namespace: false,
    };
    let store = of_kind("store", NodeKind::Constant, "store");
    assert_eq!(
        pick("store.get", vec![store], &imports),
        Some(("store".into(), ResolvedBy::Import))
    );
}
