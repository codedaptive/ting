// codechi:test zit
//! Tests for `multi_return_applies`: more than one return place, or a tuple, beyond the interface rows.

use super::body_statements::body_statements;
use super::multi_return_applies::multi_return_applies;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn multi_return_applies_to_places_and_tuples() {
    let rows: [(&str, Language, &str, bool); 6] = [
        ("rust two returns", Rust, "fn f() -> i32 { return 1; return 2; }", true),
        ("rust return in closure", Rust, "fn f() { let c = || { return 1; }; }", false),
        ("rust tuple statement", Rust, "fn f() { (a, b); }", false),
        ("python bare return", Python, "def f():\n    return\n", false),
        ("python two returns", Python, "def f():\n    return 1\n    return 2\n", true),
        ("rust return after a statement", Rust, "fn f() -> i32 { a(); return 1; }", false),
    ];
    for (name, language, content, expected) in rows {
        let actual = with_function(content, language, (1, 0), |_, body| {
            multi_return_applies(body, &body_statements(body), language)
        });
        assert_eq!(actual, expected, "{name}");
    }
}
