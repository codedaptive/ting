// codechi:test rit
//! `CppUsingMemo::clear`: a file's `using`s and the project's namespace aliases are kept from the first read until
//! `clear`.

use super::cpp_using_memo::CppUsingMemo;
use ::resolve_base::context::MemoryContext;

fn file(text: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", text);
    ctx
}

fn using_lines(memo: &CppUsingMemo, ctx: &MemoryContext) -> Vec<usize> {
    memo.usings("a.hpp", ctx).iter().map(|u| u.line).collect()
}

#[test]
fn zut_memo_keeps_the_first_read_until_cleared() {
    let mut memo = CppUsingMemo::default();
    let first = file("using ns::T;\nnamespace L = lib;\n");
    assert_eq!(using_lines(&memo, &first), [1, 2]);
    assert_eq!(memo.namespace_aliases(&first).get("L").map(String::as_str), Some("lib"));
    // A context whose file changed: the memo still answers from its first read.
    let changed = file("struct S;\n\nusing ns::T;\n");
    assert_eq!(using_lines(&memo, &changed), [1, 2]);
    assert!(memo.namespace_aliases(&changed).contains_key("L"));
    memo.clear();
    assert!(memo.records.borrow().is_empty());
    assert_eq!(using_lines(&memo, &changed), [3]);
    assert!(memo.namespace_aliases(&changed).is_empty());
}
