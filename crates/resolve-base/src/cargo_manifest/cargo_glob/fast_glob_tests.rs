// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_fastpaths_and_nested_token_context_match_the_oracle() {
    // All booleans below: picomatch 4.0.7, {dot:false}. The two fastpath passes differ from tokenization.
    let cases = [
        ("a.*", "a.", true),
        ("a.*", "a./", false),
        (".*", ".", false),
        (".*", "..", true),
        (".*", ".a", true),
        ("*.*", "a.", false),
        ("*.*", "a.x", true),
        ("*.*", ".x", false),
        ("*/*", "/b", true),
        ("*/*", "a/b", true),
        ("*/*", "a/.b", false),
        ("**/*", "a/b", true),
        ("**/*", "a/.b", false),
        ("**/*.*", "a/b.x", true),
        ("**/*.*", "a/.b.x", false),
        ("**/.*", "a/.b", true),
        ("**/.*", "a/b", false),
        ("*.rs", "a.rs/", true),
        ("*.rs", ".a.rs", false),
        ("!a.*", "a.", false),
        ("!a.*", "b", true),
        (r"crates/\*", "crates/*", true),
        (r"crates/\*", "crates/*/", false),
        (r"crates/\[x\]", "crates/[x]", true),
        (r"crates/\[x\]", "crates/[x]/", false),
        ("crates/@(*)", "crates/.hidden", true),
        ("crates/@(*)", "crates/", true),
        ("crates/c!(*)z", "crates/c.hiddenz", false),
        ("crates/{*,a}", "crates/.hidden", true),
        ("crates/{*,a}", "crates/", true),
        ("crates/!(*.d).ts", "crates/.d.ts", false),
        ("crates/!(*.d).ts", "crates/.ts", true),
        ("crates/**/**", "crates", true),
        ("crates/**/**", "crates/a", true),
        ("crates/**/**", "crates/.hidden", false),
        ("+(*(a)|*(b))", "abba", true),
        ("+(*(a)|*(b))", "c", false),
        ("crates/a.*", "crates/a.", true),
        ("crates/***", "crates/a", true),
        ("crates/***", "crates/a/b", false),
    ];
    let mut failures = Vec::new();
    for (pattern, path, expected) in cases {
        if CargoGlob::new(pattern).unwrap().is_match(path) != expected {
            failures.push(format!("{pattern:?} / {path:?}: expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn cargo_glob_matches_regex_state_and_escape_interactions() {
    // Oracle: picomatch 4.0.7 makeRe(p,{dot:false}) and pm(p,{dot:false})(path).
    // parse.js 672–710, 765–769, 1028–1037 and 1082–1084 retain regex state and normalize escaped separators.
    for (pattern, yes, no) in [
        (r"crates/(?=(a))\1*", "crates/a", "crates/b"),
        (r"crates/(a)+\1*", "crates/aa", "crates/a"),
        (r#"crates/"a\*"*"#, "crates/a*", "crates/a"),
        (r"crates/\.*", "crates/.a", "crates/a"),
        (r"crates\/**", "crates/a/b", "crates/.a"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern:?}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern:?}: {no:?}");
    }
}
