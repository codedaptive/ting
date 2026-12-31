// codechi:test rit
//! `resolve_object_literal_binding`: a member through the binding its property names (fork
//! name-matcher.ts:15571-15627).

use super::resolve_object_literal_binding::resolve_object_literal_binding;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

const SOURCE: &str = "import { Imported } from './lib';\nfunction Vs(a){ return a; }\nconst n = 1;\nconst Ws = { clone: Vs, merge: Hs, size: n, imp: Imported };\nfunction wrap(Vs) { const Inner = { clone: Vs }; }\nfunction outer() { const Vs = 2; const Deep = { clone: Vs }; }\n";

fn at(id: &str, kind: NodeKind, name: &str, file: &str, (sl, sc): (u32, u32), (el, ec): (u32, u32)) -> Node {
    let mut n = node(id, kind, name, name, file, Language::Javascript, sl);
    (n.end_line, n.start_column, n.end_column) = (el, sc, ec);
    n
}

#[test]
fn zut_resolve_object_literal_binding_follows_the_lexical_binding() {
    let holders = [
        at("Ws", NodeKind::Constant, "Ws", "app.js", (4, 6), (4, 59)),
        at("Inner", NodeKind::Constant, "Inner", "app.js", (5, 26), (5, 47)),
        at("Deep", NodeKind::Constant, "Deep", "app.js", (6, 39), (6, 59)),
    ];
    let mut wrap = at("wrap", NodeKind::Function, "wrap", "app.js", (5, 0), (5, 50));
    wrap.signature = Some("(Vs)".into());
    let mut outer = at("outer", NodeKind::Function, "outer", "app.js", (6, 0), (6, 62));
    outer.signature = Some("()".into());
    let mut imported = at("Imported", NodeKind::Function, "Imported", "lib.js", (1, 7), (1, 29));
    imported.is_exported = Some(true);
    let mut nodes = vec![
        at("Vs", NodeKind::Function, "Vs", "app.js", (2, 0), (2, 27)),
        at("n", NodeKind::Constant, "n", "app.js", (3, 6), (3, 11)),
        at("Vs-const", NodeKind::Constant, "Vs", "app.js", (6, 25), (6, 31)),
        wrap,
        outer,
        imported,
    ];
    nodes.extend(holders.iter().cloned());
    let mut ctx = context_of(nodes);
    ctx.add_file("app.js", SOURCE);
    ctx.add_file("lib.js", "export function Imported() {}\n");
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    let reads = ReferenceKind::Edge(EdgeKind::References);
    for (holder, member, kind, expected) in [
        (0, "clone", calls, Some("Vs")),
        (0, "merge", calls, None),
        (0, "size", calls, None),
        (0, "size", reads, Some("n")),
        (0, "imp", calls, Some("Imported")),
        (0, "gone", calls, None),
        (1, "clone", calls, None),
        (2, "clone", calls, None),
        (2, "clone", reads, Some("Vs-const")),
    ] {
        let container = &holders[holder];
        let r = uref("run", &format!("{}.{member}", container.name), kind, "app.js", Language::Javascript, 9);
        let hit = resolve_object_literal_binding(container, member, &r, &ctx, &JsImportResolver::new());
        let answer = hit.map(|h| (h.target_node_id, h.confidence, h.resolved_by));
        let expected = expected.map(|id| (id.to_owned(), 0.85, ResolvedBy::InstanceMethod));
        assert_eq!(answer, expected, "{}.{member} {kind:?}", container.name);
    }
}
