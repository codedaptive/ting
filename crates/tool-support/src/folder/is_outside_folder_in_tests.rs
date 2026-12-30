// codechi:test zut
use super::is_outside_folder_in::index_path;

#[test]
fn index_path_normalises_or_refuses() {
    let rows: [(&str, &str, Option<&str>); 13] = [
        ("plain path kept", "src/lib.rs", Some("src/lib.rs")),
        ("one part kept", "a", Some("a")),
        ("empty part dropped", "a//b", Some("a/b")),
        ("dot parts dropped", "./a/./b", Some("a/b")),
        ("trailing slash dropped", "a/b/", Some("a/b")),
        ("dot-dot first", "../a", None),
        ("dot-dot in the middle", "a/../b", None),
        ("dot-dot last", "a/..", None),
        ("dot-dot alone", "..", None),
        ("empty", "", None),
        ("dot", ".", None),
        ("dot slash", "./", None),
        ("slash", "/", None),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, relative, expected)| {
            let got = index_path(relative);
            (got.as_deref() != expected).then(|| format!("{case}: {relative:?} gave {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
