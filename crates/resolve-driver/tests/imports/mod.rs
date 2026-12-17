use resolve_base_model::{test_support::uref, types::{ResolvedBy, UnresolvedRef}};
use shared_model::fixtures::node;
use resolve_context_memory::{BoundImport, context_of};
use resolve_driver::ReferenceResolver;
use shared_model::{EdgeKind, Language, Node, NodeKind};

pub fn func(id: &str, name: &str, file: &str, language: Language) -> Node {
    node(
        id,
        NodeKind::Function,
        name,
        &format!("{file}::{name}"),
        file,
        language,
        1,
    )
}

pub fn call(name: &str) -> UnresolvedRef {
    uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        "a/main.ts",
        Language::Typescript,
        5,
    )
}

pub fn pick(
    r: &UnresolvedRef,
    nodes: Vec<Node>,
    imports: Option<&BoundImport<'_>>,
) -> Option<(String, ResolvedBy)> {
    let ctx = context_of(nodes);
    let resolver = ReferenceResolver::new(&ctx);
    let resolver = match imports {
        Some(i) => resolver.with_imports(i),
        None => resolver,
    };
    resolver
        .resolve_one(r)
        .map(|m| (m.target_node_id, m.resolved_by))
}
