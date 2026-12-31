// codechi:test rit
use super::*;
use ::strip_comments::strip_comments::blank_string_contents;
#[test]
fn literal_and_runtime_specifiers_diverge_only_at_the_argument() {
    for (text, runtime) in [
        ("import('a')", false),
        ("import('a', { with: {} })", false),
        ("import('a'+name)", true),
        ("import(`a/${name}`)", true),
        ("import()", false),
    ] {
        let stripped = blank_string_contents(text, None);
        assert_eq!(
            is_runtime_import_argument(&stripped, text, 7),
            runtime,
            "{text}"
        );
    }
}
