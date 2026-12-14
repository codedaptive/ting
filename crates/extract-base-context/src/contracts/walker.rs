use crate::{ExtractorContext, NodeExtra};
use shared_model::{EdgeKind, NodeKind, ReferenceKind};
use tree_sitter::Node;

/// A file with a multibyte comment, two declarations, a call and an import.
pub const SOURCE: &str = "/*😀*/ function first() { run(); }\nfunction second() {}\nimport 'pkg';";

/// Check a walker at file entry on the TypeScript fixture.
pub fn walker(ctx: &mut ExtractorContext, root: Node) {
    let first = root.named_child(1).unwrap();
    let second = root.named_child(2).unwrap();
    let import = root.named_child(3).unwrap();
    let body = first.child_by_field_name("body").unwrap();
    let source = ctx.walk_source();
    assert_eq!(source.node_text(root), SOURCE);
    assert_eq!(ctx.position(0, source.start_byte(first)), (1, 7));
    assert_eq!(ctx.position(1, source.start_byte(second)), (2, 0));
    let before = ctx.node_stack.clone();
    assert!(ctx.create_node(NodeKind::Constant, "", first, NodeExtra::default()).is_none());
    let index = ctx.create_node(NodeKind::Constant, "owner", first, NodeExtra::default()).unwrap();
    let owner = ctx.result.nodes[index].id.clone();
    assert_eq!(ctx.result.nodes[index].start_column, 7);
    ctx.push_scope(owner.clone());
    assert_eq!(ctx.node_stack.last(), Some(&owner));
    ctx.add_ref("target".into(), EdgeKind::References, second);
    let reference = ctx.result.unresolved_references.last().unwrap();
    assert_eq!((&reference.from_node_id, reference.line, reference.column), (&owner, 2, 0));
    assert_eq!(reference.reference_name, "target");
    let calls = |ctx: &ExtractorContext| ctx.result.unresolved_references.iter()
        .filter(|r| r.from_node_id == owner && r.reference_name == "run" && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .count();
    ctx.walk_initializer(body, &owner);
    assert_eq!(calls(ctx), 1);
    ctx.visit_function_body(body, &owner);
    assert_eq!(calls(ctx), 2);
    ctx.pop_scope();
    assert_eq!(ctx.node_stack, before);
    ctx.visit_node(first);
    ctx.visit_from_hook(second);
    ctx.extract_import(import);
    for name in ["first", "second"] {
        assert!(ctx.result.nodes.iter().any(|n| n.name == name && n.kind == NodeKind::Function));
    }
    assert!(ctx.result.nodes.iter().any(|n| n.kind == NodeKind::Import && n.name.contains("pkg")));
    let rows = ctx.result.nodes.len();
    ctx.cancel.set();
    ctx.visit_node(first);
    assert_eq!(ctx.result.nodes.len(), rows);
}
