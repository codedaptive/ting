// codechi:test zit
//! Tests for `defer_applies`: what counts as deferred work beyond the interface rows.

use super::defer_applies::defer_applies;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn defer_applies_to_own_body_only() {
    let rows: [(&str, Language, &str, bool); 5] = [
        ("rust let in closure", Rust, "fn f() { || { let y = 1; }; }", true),
        ("rust let in nested fn", Rust, "fn f() { fn g() { let x = 1; } }", false),
        ("rust other macro", Rust, "fn f() { println!(\"x\"); }", false),
        ("python try without finally", Python, "def f():\n    try:\n        g()\n    except E:\n        pass\n", false),
        ("python yield from", Python, "def f(xs):\n    yield from xs\n", true),
    ];
    for (name, language, content, expected) in rows {
        let actual = with_function(content, language, (1, 0), |function, body| {
            defer_applies(function, Some(body), content, language)
        });
        assert_eq!(actual, expected, "{name}");
    }
}
