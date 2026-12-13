use super::*;

fn check((tool, args): (&str, Value)) {
    let repo = repo("all-stale-source");
    stale(&repo, "src/lib.rs", SOURCE);
    let result = call(&repo.project(), tool, args);
    assert!(!result.is_error, "{tool}: {:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.contains("src/lib.rs"), "{tool}: {text}");
    assert!(!text.contains("let marker = 8"), "{tool}: {text}");
    assert!(text.ends_with("\n\nStale: src/lib.rs\nIndex: no revision write 1"), "{tool}: {text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check;
        node_with_code: (("node", json!({"symbol":"target", "includeCode":true}))),
        node_file_view: (("node", json!({"file":"src/lib.rs"}))),
        explore: (("explore", json!({"query":"target"}))),
    );
}
