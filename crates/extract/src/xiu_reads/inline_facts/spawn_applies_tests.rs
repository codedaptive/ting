// codechi:test zit
//! Tests for `spawn_applies`: closures count, nested functions and other names do not.

use super::spawn_applies::spawn_applies;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn spawn_applies_to_own_body_calls() {
    let rows: [(&str, Language, &str, bool); 5] = [
        ("rust other call", Rust, "fn f() { other(h); }", false),
        ("rust in closure", Rust, "fn f() { || spawn(h); }", true),
        ("rust in nested fn", Rust, "fn f() { fn g() { spawn(h); } }", false),
        ("python in lambda", Python, "def f():\n    return lambda: pool.submit(g)\n", true),
        ("python Rust-only name", Python, "def f():\n    return scope(g)\n", false),
    ];
    for (name, language, content, expected) in rows {
        let actual = with_function(content, language, (1, 0), |_, body| spawn_applies(body, content, language));
        assert_eq!(actual, expected, "{name}");
    }
}
