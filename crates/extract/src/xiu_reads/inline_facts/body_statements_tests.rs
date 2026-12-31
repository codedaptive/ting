// codechi:test zit
//! Tests for `body_statements`: comments, empty statements and an opening docstring are not counted.

use super::body_statements::body_statements;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn body_statements_counts_statements() {
    let rows: [(&str, Language, &str, usize); 4] = [
        ("rust comment and empty statement", Rust, "fn f() {\n    // note\n    a(); ;\n}", 1),
        ("python docstring only", Python, "def f():\n    \"doc\"\n", 0),
        ("python second string counts", Python, "def f():\n    \"doc\"\n    \"two\"\n", 1),
        ("python comment", Python, "def f():\n    # note\n    a()\n", 1),
    ];
    for (name, language, content, expected) in rows {
        let count = with_function(content, language, (1, 0), |_, body| body_statements(body).len());
        assert_eq!(count, expected, "{name}");
    }
}
