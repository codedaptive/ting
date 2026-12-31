// codechi:test zit
//! Tests for `captures_applies`: reads of any enclosing function's names, beyond the interface rows.

use super::captures_applies::captures_applies;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn captures_applies_to_enclosing_names() {
    let rows: [(&str, Language, &str, (u32, u32), bool); 4] = [
        ("python two levels out", Python, "def a(x):\n    def b():\n        def c():\n            return x\n", (3, 8), true),
        ("python attribute name", Python, "def outer(x):\n    def inner(o):\n        return o.x\n", (2, 4), false),
        ("python own local", Python, "def outer(x):\n    def inner():\n        x = 2\n        return x\n", (2, 4), false),
        ("rust closure parameter", Rust, "fn outer(y: i32) {\n    fn inner() { |y| y; }\n}", (2, 4), false),
    ];
    for (name, language, content, position, expected) in rows {
        let actual = with_function(content, language, position, |function, body| {
            captures_applies(function, body, content, language)
        });
        assert_eq!(actual, expected, "{name}");
    }
}
