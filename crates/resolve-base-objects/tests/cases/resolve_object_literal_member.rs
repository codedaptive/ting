//! `resolve_object_literal_member`: a member found by containment (fork name-matcher.ts:15431-15479).

use resolve_base_objects::resolve_object_literal_member;
use resolve_context_memory::MemoryContext;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

const SOURCE: &str = "const api = {\n  call() { const helper = () => 1; },\n  get: () => 2,\n  value: 3,\n  alias,\n};\nfunction alias() {}\n";

fn at(id: &str, kind: NodeKind, name: &str, (sl, sc): (u32, u32), (el, ec): (u32, u32)) -> Node {
    let mut n = node(id, kind, name, name, "app.js", Language::Javascript, sl);
    (n.end_line, n.start_column, n.end_column) = (el, sc, ec);
    n
}

/// The literal's nodes; its text is readable only `with_file`.
fn fixture(with_file: bool) -> (Node, MemoryContext) {
    let api = at("api", NodeKind::Constant, "api", (1, 6), (6, 1));
    let mut ctx = context_of(vec![
        api.clone(),
        at("call", NodeKind::Function, "call", (2, 2), (2, 36)),
        at("helper", NodeKind::Function, "helper", (2, 17), (2, 33)),
        at("get-prop", NodeKind::Property, "get", (3, 2), (3, 14)),
        at("get-fn", NodeKind::Function, "get", (3, 2), (3, 14)),
        at("value", NodeKind::Property, "value", (4, 2), (4, 10)),
        at("alias", NodeKind::Function, "alias", (7, 0), (7, 19)),
    ]);
    if with_file {
        ctx.add_file("app.js", SOURCE);
    }
    (api, ctx)
}

#[test]
fn zut_resolve_object_literal_member_finds_members_by_containment() {
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    let reads = ReferenceKind::Edge(EdgeKind::References);
    for (with_file, member, kind, expected) in [
        (true, "call", calls, Some("call")),
        (true, "get", calls, Some("get-fn")),
        (true, "get", reads, Some("get-fn")),
        (true, "value", reads, Some("value")),
        (true, "value", calls, None),
        (true, "alias", calls, None),
        (true, "helper", calls, None),
        (true, "gone", calls, None),
        (false, "call", calls, Some("call")),
        (false, "helper", calls, None),
        (false, "alias", calls, None),
    ] {
        let (api, ctx) = fixture(with_file);
        let r = uref("run", &format!("api.{member}"), kind, "app.js", Language::Javascript, 9);
        let hit = resolve_object_literal_member(&api, member, &r, &ctx, 0.7, ResolvedBy::Fuzzy);
        let answer = hit.map(|h| (h.target_node_id, h.confidence, h.resolved_by));
        let expected = expected.map(|id| (id.to_owned(), 0.7, ResolvedBy::Fuzzy));
        assert_eq!(answer, expected, "{member} {kind:?} with_file={with_file}");
    }
}
