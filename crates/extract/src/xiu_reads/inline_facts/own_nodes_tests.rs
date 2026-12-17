// codechi:test zit
//! Tests for `own_nodes`: nested functions are never entered; closures and lambdas only when asked.

use super::own_nodes::own_nodes;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn own_nodes_stops_at_nested_functions() {
    let rust = "fn f() { let a = || { let b = 1; }; fn g() { let c = 2; } }";
    let python = "def f():\n    x = lambda: (yield)\n    def g():\n        yield\n    yield\n";
    let rows: [(&str, Language, &str, bool, &str, usize); 4] = [
        ("rust with closures", Rust, rust, true, "let_declaration", 2),
        ("rust without closures", Rust, rust, false, "let_declaration", 1),
        ("python with lambdas", Python, python, true, "yield", 2),
        ("python without lambdas", Python, python, false, "yield", 1),
    ];
    for (name, language, content, closures, kind, expected) in rows {
        let count = with_function(content, language, (1, 0), |_, body| {
            own_nodes(body, language, closures).iter().filter(|node| node.kind() == kind).count()
        });
        assert_eq!(count, expected, "{name}");
    }
}
