// codechi:test zit
//! Tests for `find_call`.

use super::find_call::find_call;
use super::CallPosition;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language::{self, Python, Rust};

#[test]
fn find_call_finds_the_call_whose_name_spans_the_position() {
    // (name, language, content, call kind, (line, col, end_col), the found call's text or None)
    let rows: [(&str, Language, &str, &str, (u32, u32, u32), Option<&str>); 8] = [
        ("rust name", Rust, "fn main(){f(g(x));}", "call_expression", (1, 10, 11), Some("f(g(x))")),
        ("rust inner", Rust, "fn main(){f(g(x));}", "call_expression", (1, 12, 13), Some("g(x)")),
        ("rust method", Rust, "fn main(){o.m(x);}", "call_expression", (1, 12, 13), Some("o.m(x)")),
        ("rust turbofish path", Rust, "fn main(){a::f::<T>(x);}", "call_expression", (1, 13, 14), Some("a::f::<T>(x)")),
        ("rust second line", Rust, "fn main(){\n  f(x);\n}", "call_expression", (2, 2, 3), Some("f(x)")),
        ("rust line past the end", Rust, "fn main(){f(x);}", "call_expression", (9, 10, 11), None),
        ("python attribute", Python, "a.b.f(x)", "call", (1, 4, 5), Some("a.b.f(x)")),
        ("python partial span", Python, "foo(x)", "call", (1, 0, 2), None),
    ];
    for (name, language, content, call_kind, (line, col, end_col), expected) in rows {
        let tree = xiu_tree(content, language).expect("tree");
        let found = find_call(&tree, content, call_kind, CallPosition { line, col, end_col });
        assert_eq!(found.map(|node| &content[node.byte_range()]), expected, "{name}");
    }
}
