// codechi:test zit
//! Tests for `inline_params`: parameter forms beyond the interface rows.

use super::inline_params::inline_params;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn inline_params_names_each_form() {
    let rows: [(&str, Language, &str, &[(Option<&str>, &str)]); 3] = [
        (
            "rust typed self and attribute",
            Rust,
            "fn f(self: Box<Self>, #[cfg(x)] a: u8) {}",
            &[(Some("self"), "self: Box<Self>"), (Some("a"), "a: u8")],
        ),
        ("rust wildcard", Rust, "fn f(_: u8) {}", &[(None, "_: u8")]),
        ("python keyword only", Python, "def f(*, a=1, **k):\n    pass\n", &[(Some("a"), "a=1"), (Some("k"), "**k")]),
    ];
    for (name, language, content, expected) in rows {
        let actual = with_function(content, language, (1, 0), |function, _| inline_params(function, content));
        let actual: Vec<(Option<&str>, &str)> =
            actual.iter().map(|param| (param.name.as_deref(), param.text.as_str())).collect();
        assert_eq!(actual, expected, "{name}");
    }
}
