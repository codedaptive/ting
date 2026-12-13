use super::*;

fn check((tool, args): (&str, Value)) {
    let repo = repo("all-stale-used");
    stale(&repo, "src/lib.rs", SOURCE);
    let result = call(&repo.project(), tool, args);
    assert!(!result.is_error, "{tool}: {:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.contains("src/lib.rs"), "{tool}: {text}");
    assert!(text.ends_with("\n\nStale: src/lib.rs\nIndex: no revision write 1"), "{tool}: {text}");
}

fn unused_file() {
    let repo = repo("all-stale-unused");
    stale(&repo, "src/other.rs", OTHER);
    let result = call(&repo.project(), "search", json!({"query":"target"}));
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.contains("src/lib.rs"), "{text}");
    assert!(!text.contains("Stale: src/other.rs"), "{text}");
    assert!(text.ends_with("\n\nIndex: no revision write 1"), "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check;
        search: (("search", json!({"query":"target"}))),
        grep: (("grep", json!({"pattern":"marker"}))),
        node_symbol: (("node", json!({"symbol":"target"}))),
        node_file_view: (("node", json!({"file":"src/lib.rs"}))),
        explore: (("explore", json!({"query":"target"}))),
    );
    scenarios!(cases;
        unused_file,
    );
}
