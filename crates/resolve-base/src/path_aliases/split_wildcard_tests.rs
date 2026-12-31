// codechi:test zut
//! `split_wildcard` cuts at the first `*`.

use super::split_wildcard::split_wildcard;

#[test]
fn a_wildcard_pattern_splits_into_prefix_and_suffix() {
    let p = split_wildcard("@app/*", vec!["src/*".into()]);
    assert_eq!(
        (p.prefix.as_str(), p.suffix.as_str(), p.has_wildcard),
        ("@app/", "", true)
    );
    let p = split_wildcard("@x/*/index", vec![]);
    assert_eq!((p.prefix.as_str(), p.suffix.as_str()), ("@x/", "/index"));
}

#[test]
fn a_literal_pattern_is_all_prefix() {
    let p = split_wildcard("config", vec!["src/config.ts".into()]);
    assert_eq!(
        (p.prefix.as_str(), p.suffix.as_str(), p.has_wildcard),
        ("config", "", false)
    );
    assert_eq!(p.replacements, ["src/config.ts"]);
}
