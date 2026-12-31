// codechi:test zut
use super::split_glob;

#[test]
fn cargo_glob_alternatives_split_only_outside_nested_forms() {
    let input: Vec<_> = "a|@(b|c)|{d,e}".encode_utf16().collect();
    let parts: Vec<_> = split_glob(&input, 124)
        .into_iter()
        .map(String::from_utf16_lossy)
        .collect();
    assert_eq!(parts, ["a", "@(b|c)", "{d,e}"]);
}
