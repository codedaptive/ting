// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_quoted_atoms_do_not_consume_quote_characters() {
    // Oracle: double quotes are removed; single quotes are literal.
    assert!(CargoGlob::new("crates/\"alpha\"*")
        .unwrap()
        .is_match("crates/alphabet"));
    assert!(!CargoGlob::new("crates/'alpha'*")
        .unwrap()
        .is_match("crates/alpha"));
}

#[test]
fn cargo_glob_double_quotes_preserve_regex_escapes_and_escaped_quotes() {
    // Oracle 4.0.7 emits a\\d and a\\\"b from the quoted prefixes, then the usual star expression.
    for (pattern, yes, no) in [
        (r#""a\d"*"#, "a1", "ad"),
        (r#""a\"b"*"#, "a\"b", "ab"),
        (r#""a\*"*"#, "a*", "a"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern}: {no:?}");
    }
}
