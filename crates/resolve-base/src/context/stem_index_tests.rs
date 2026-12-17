// codechi:test zut
use super::stem_index::stem_index;

#[test]
fn paths_group_by_lowered_stem_in_input_order() {
    let files: Vec<String> = [
        "app/z/ALPHA.CPY",
        "app/a/alpha.cpy",
        "lib\\win\\Beta.cbl",
        "app/NOEXT",
        "app/.cpy",
        "app/A.B.cpy",
        "app/ÄBC.cpy",
    ]
    .map(String::from)
    .to_vec();
    let index = stem_index(&files);
    let rows: [(&str, &[&str]); 6] = [
        ("alpha", &["app/z/ALPHA.CPY", "app/a/alpha.cpy"]),
        ("beta", &["lib\\win\\Beta.cbl"]),
        ("noext", &["app/NOEXT"]),
        (".cpy", &["app/.cpy"]),
        ("a.b", &["app/A.B.cpy"]),
        ("äbc", &["app/ÄBC.cpy"]),
    ];
    for (key, expected) in rows {
        assert_eq!(index.get(key).cloned().unwrap_or_default(), expected, "{key}");
    }
    assert_eq!(index.len(), 6);
}
