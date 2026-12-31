// codechi:test rit
use super::declaration_text::declaration_text;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

// 4fdda779 frameworks/react.ts:832-840: the node's lines, the last cut at its end column when it has one, the first
// from its start column, in UTF-16 units.

fn binding(start_line: u32, end_line: u32, start_column: u32, end_column: u32) -> Node {
    let mut n = node("b", NodeKind::Constant, "B", "B", "src/a.tsx", Language::Tsx, start_line);
    n.end_line = end_line;
    n.start_column = start_column;
    n.end_column = end_column;
    n
}

fn text_of(source: &str, n: &Node) -> String {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.tsx", source);
    declaration_text(n, &ctx)
}

#[test]
fn second_declarator_of_a_line() {
    assert_eq!(text_of("const A = lazy(a), B = lazy(b);", &binding(1, 1, 19, 30)), "B = lazy(b)");
}

#[test]
fn several_lines_without_an_end_column() {
    assert_eq!(text_of("x\nconst B = f(\n  1);\ny", &binding(2, 3, 6, 0)), "B = f(\n  1);");
}

#[test]
fn columns_count_utf16_units() {
    // `é` is one UTF-16 unit and two bytes: column 13 is where `B` starts.
    assert_eq!(text_of("const \u{e9} = 1, B = 2", &binding(1, 1, 13, 0)), "B = 2");
}

#[test]
fn file_without_the_lines_gives_nothing() {
    assert_eq!(text_of("one line", &binding(5, 6, 0, 0)), "");
    assert_eq!(declaration_text(&binding(1, 1, 0, 0), &MemoryContext::default()), "");
}
