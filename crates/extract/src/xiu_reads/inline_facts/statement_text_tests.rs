// codechi:test zit
//! Tests for `statement_text`: the one statement as written, without `return` or a trailing `;`, or `None` when it
//! is not an expression.

use super::body_statements::body_statements;
use super::statement_text::statement_text;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn statement_text_strips_return_and_semicolon_or_answers_none() {
    let rows: [(&str, Language, &str, Option<&str>); 6] = [
        ("rust bare return", Rust, "fn f() { return; }", None),
        ("rust let", Rust, "fn f() { let x = 1 ; }", None),
        ("rust returned call", Rust, "fn f() { return g(1) ; }", Some("g(1)")),
        ("python bare return", Python, "def f():\n    return\n", None),
        ("python tuple statement", Python, "def f():\n    a, b\n", Some("a, b")),
        ("python assignment", Python, "def f():\n    x = 1\n", None),
    ];
    for (name, language, content, expected) in rows {
        let actual = with_function(content, language, (1, 0), |_, body| {
            statement_text(body_statements(body)[0], content)
        });
        assert_eq!(actual.as_deref(), expected, "{name}");
    }
}
