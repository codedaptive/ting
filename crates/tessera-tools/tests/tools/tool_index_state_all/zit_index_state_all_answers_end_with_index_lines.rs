use super::*;

fn check((tool, args, evidence): (&str, Value, &str)) {
    let repo = shared_repo();
    let result = if tool == "suspects" {
        repo.call("suspects", args)
    } else {
        call(&repo.project(), tool, args)
    };
    assert!(!result.is_error, "{tool}: {:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.contains(evidence), "{tool}: {text}");
    assert!(text.ends_with("\n\nIndex: no revision write 1"), "{tool}: {text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check;
        files: (("files", json!({"format":"flat"}), "src/lib.rs")),
        search_hit: (("search", json!({"query":"target"}), "src/lib.rs")),
        search_no_results: (("search", json!({"query":"zzmissingxyz"}), "No results")),
        grep_hit: (("grep", json!({"pattern":"marker"}), "src/lib.rs")),
        grep_no_match: (("grep", json!({"pattern":"zzmissingxyz"}), "zzmissingxyz")),
        suspects: (("suspects", json!({}), "suspect")),
        node_symbol: (("node", json!({"symbol":"target"}), "src/lib.rs")),
        node_symbol_not_found: (("node", json!({"symbol":"zzmissingxyz"}), "No symbol \"zzmissingxyz\" found in the index")),
        node_file_view: (("node", json!({"file":"src/lib.rs"}), "target")),
        explore: (("explore", json!({"query":"target"}), "src/lib.rs")),
    );
}
