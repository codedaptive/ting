// codechi:test zit
//! Tests for `find_function`: the function that starts exactly at the position, and whether it has a body, or none.

use super::find_function::find_function;
use super::node_text::node_text;
use super::FunctionPosition;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language::{Python, Rust};

#[test]
fn find_function_matches_the_start_position() {
    let rows = [
        ("rust nested", Rust, "fn outer() {\n    fn inner() {}\n}", (2, 4), Some(("inner", true))),
        ("rust trait declaration", Rust, "trait T {\n    fn f(&self);\n}", (2, 4), Some(("f", false))),
        ("python after decorator", Python, "@d\ndef f():\n    pass\n", (2, 0), Some(("f", true))),
        ("python decorator line", Python, "@d\ndef f():\n    pass\n", (1, 0), None),
        ("rust column off by one", Rust, "fn f() {}", (1, 1), None),
        ("rust line zero", Rust, "fn f() {}", (0, 0), None),
        ("rust past the end", Rust, "fn f() {}", (9, 9), None),
    ];
    for (name, language, content, (start_line, start_column), expected) in rows {
        let tree = xiu_tree(content, language).expect("parses");
        let found = find_function(&tree, content, language, FunctionPosition { start_line, start_column });
        let actual = found.and_then(|(function, body)| {
            function.child_by_field_name("name").map(|name| (node_text(name, content), body.is_some()))
        });
        assert_eq!(actual, expected, "{name}");
    }
}
