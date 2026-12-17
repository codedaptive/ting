// codechi:test zit
//! Tests for `last_segment`: the last path segment of each callee form.

use super::body_statements::body_statements;
use super::last_segment::last_segment;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn last_segment_of_each_callee() {
    let rows: [(&str, Language, &str, Option<&str>); 6] = [
        ("rust name", Rust, "fn f() { go(h); }", Some("go")),
        ("rust path", Rust, "fn f() { tokio::spawn(h); }", Some("spawn")),
        ("rust method", Rust, "fn f() { rt.spawn_blocking(h); }", Some("spawn_blocking")),
        ("rust turbofish", Rust, "fn f() { scope::<T>(h); }", Some("scope")),
        ("python attribute", Python, "def f():\n    pool.submit(g)\n", Some("submit")),
        ("python parenthesized", Python, "def f():\n    (g)(x)\n", None),
    ];
    for (name, language, content, expected) in rows {
        let actual = with_function(content, language, (1, 0), |_, body| {
            let call = body_statements(body)[0].named_child(0).expect("a call");
            last_segment(call.child_by_field_name("function").expect("a callee"), content)
        });
        assert_eq!(actual, expected, "{name}");
    }
}
