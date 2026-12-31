// codechi:test zit
//! Tests for `function_bindings`: parameters and locals bind names; types, defaults, paths and attributes do not.

use super::function_bindings::function_bindings;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn function_bindings_lists_parameters_and_locals() {
    let rows: [(&str, Language, &str, &[&str]); 2] = [
        (
            "rust",
            Rust,
            "fn f(a: T, (b, c): (T, T)) { let Some(d) = e else { return }; for g in h {} fn i(j: T) {} }",
            &["a", "b", "c", "d", "g"],
        ),
        (
            "python",
            Python,
            "def f(a, b=c, *d, e: T = x, **g):\n    h = 1\n    i.j = 2\n    for k in l:\n        pass\n    def m(n):\n        o = 1\n",
            &["a", "b", "d", "e", "g", "h", "k"],
        ),
    ];
    for (name, language, content, expected) in rows {
        let mut actual = with_function(content, language, (1, 0), |function, body| {
            function_bindings(function, body, content, language)
        });
        actual.sort_unstable();
        assert_eq!(actual, expected, "{name}");
    }
}
