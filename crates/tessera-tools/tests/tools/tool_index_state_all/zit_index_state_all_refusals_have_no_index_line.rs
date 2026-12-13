use super::*;

fn check((tool, args, evidence): (&str, Value, &str)) {
    let repo = shared_repo();
    let result = call(&repo.project(), tool, args);
    let text = &result.content[0].text;
    assert!(text.contains(evidence), "{tool}: {text}");
    assert!(!text.contains("Index:"), "{tool}: {text}");
    assert!(!text.contains("\"indexState\""), "{tool}: {text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check;
        search_no_query: (("search", json!({}), "query")),
        grep_no_pattern: (("grep", json!({}), "pattern")),
        grep_invalid_regex: (("grep", json!({"pattern":"("}), "invalid pattern")),
        grep_json_invalid_regex: (("grep", json!({"pattern":"(", "json":true}), "invalid pattern")),
        node_no_symbol_or_file: (("node", json!({}), "symbol")),
        explore_no_query: (("explore", json!({}), "query")),
    );
}
