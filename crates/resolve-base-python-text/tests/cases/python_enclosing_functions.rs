use resolve_base_python_text::python_enclosing_functions;
use resolve_context_memory::MemoryContext;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind};

fn add(ctx: &mut MemoryContext, id: &str, kind: NodeKind, file: &str, start: u32, end: u32) {
    let mut n = node(id, kind, id, id, file, Language::Python, start);
    n.end_line = end;
    ctx.add_node(n);
}

fn ids_at(ctx: &MemoryContext, file: &str, line: u32) -> Vec<String> {
    let r = uref("x", "lg.append", EdgeKind::Calls.into(), file, Language::Python, line);
    python_enclosing_functions(&r, ctx).into_iter().map(|n| n.id).collect()
}

// Fork name-matcher.ts:699-701, 727-729: functions and methods holding the line, latest start first.
#[test]
fn zut_nested_functions_come_innermost_first() {
    let mut ctx = MemoryContext::default();
    // Added outer first, so the order below comes from the sort, not insertion.
    add(&mut ctx, "outer", NodeKind::Function, "main.py", 1, 20);
    add(&mut ctx, "method", NodeKind::Method, "main.py", 3, 15);
    add(&mut ctx, "inner", NodeKind::Function, "main.py", 5, 10);
    assert_eq!(ids_at(&ctx, "main.py", 7), ["inner", "method", "outer"]);
    assert_eq!(ids_at(&ctx, "main.py", 12), ["method", "outer"]);
}

#[test]
fn zut_start_and_end_lines_are_inclusive() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "f", NodeKind::Function, "main.py", 4, 8);
    assert_eq!(ids_at(&ctx, "main.py", 4), ["f"]);
    assert_eq!(ids_at(&ctx, "main.py", 8), ["f"]);
    assert!(ids_at(&ctx, "main.py", 3).is_empty());
    assert!(ids_at(&ctx, "main.py", 9).is_empty());
}

#[test]
fn zut_other_kinds_files_and_siblings_are_left_out() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "f", NodeKind::Function, "main.py", 1, 10);
    // Decoys: a class around the line, a function in another file over the same lines, a sibling function after it.
    add(&mut ctx, "C", NodeKind::Class, "main.py", 1, 10);
    add(&mut ctx, "g", NodeKind::Function, "other.py", 1, 10);
    add(&mut ctx, "h", NodeKind::Function, "main.py", 11, 20);
    assert_eq!(ids_at(&ctx, "main.py", 5), ["f"]);
}
