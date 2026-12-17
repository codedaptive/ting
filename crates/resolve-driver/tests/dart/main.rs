//! Dart receiver decisions through the resolution driver.

use ::resolve_context_memory::MemoryContext;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_driver::ReferenceResolver;

fn dart_node(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str, line: u32) -> Node {
    node(id, kind, name, qualified, file, Language::Dart, line)
}

fn answer(
    ctx: &MemoryContext,
    file: &str,
    source: &str,
    line: u32,
    name: &str,
    kind: EdgeKind,
) -> Option<(String, ResolvedBy, f64, Option<EdgeKind>)> {
    let text = source.lines().nth((line - 1) as usize).unwrap();
    let end = text.rfind(name).unwrap() + name.len();
    let mut r = uref("caller", name, kind.into(), file, Language::Dart, line);
    r.column = u32::try_from(text[..end].encode_utf16().count()).unwrap();
    ReferenceResolver::new(ctx).resolve_one(&r).map(|m| (m.target_node_id, m.resolved_by, m.confidence, m.edge_kind))
}

fn expected(id: &str, confidence: f64, edge: Option<EdgeKind>) -> Option<(String, ResolvedBy, f64, Option<EdgeKind>)> {
    Some((id.into(), ResolvedBy::InstanceMethod, confidence, edge))
}

fn method(id: &str, owner: &str, name: &str, file: &str, line: u32) -> Node {
    dart_node(id, NodeKind::Method, name, &format!("{owner}::{name}"), file, line)
}

mod calls;
mod extensions;
mod reads;

#[test]
fn zit_dart_type_reference_to_self_is_dropped() {
    let file = "types.source";
    let mut ctx = context_of(vec![
        dart_node("node", NodeKind::Class, "Node", "Node", file, 1),
        dart_node("other", NodeKind::Class, "Other", "Other", file, 4),
    ]);
    ctx.add_file(file, "class Node {\n  Node next;\n}\nclass Other {\n  Node next;\n}\n");
    for (from, line, expected) in [("node", 2, None), ("other", 5, Some("node"))] {
        let mut r = uref(from, "Node", EdgeKind::References.into(), file, Language::Dart, line);
        r.column = 6;
        let result = ReferenceResolver::new(&ctx).resolve_one(&r);
        assert_eq!(result.as_ref().map(|m| m.target_node_id.as_str()), expected, "{from}");
    }
}
