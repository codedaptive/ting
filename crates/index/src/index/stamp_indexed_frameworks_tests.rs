// codechi:test zut
use super::stamp_indexed_frameworks;

#[test]
fn zut_stamp_indexed_frameworks_writes_sorted_sets_resets_now_and_clears_since() {
    let rows: [(&str, &[&str], &[&str], &str, &str); 3] = [
        ("sorted", &["react", "express"], &["vue", "angular"], r#"["express","react"]"#, r#"["angular","vue"]"#),
        ("empty", &[], &[], "[]", "[]"),
        ("escaped", &["a\"b"], &["x\\y"], r#"["a\"b"]"#, r#"["x\\y"]"#),
    ];
    for (row, extracted, resolver, extracted_json, resolver_json) in rows {
        let mut writes = Vec::new();
        stamp_indexed_frameworks(
            &extracted.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            &resolver.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            &mut |key, value| writes.push((key.to_string(), value.to_string())),
        );
        let expected = [
            ("frameworks_at_index", extracted_json),
            ("frameworks_since_index", ""),
            ("resolver_frameworks_at_index", resolver_json),
            ("resolver_frameworks_now", resolver_json),
        ]
        .map(|(key, value)| (key.to_string(), value.to_string()));
        assert_eq!(writes, expected, "{row}");
    }
}
