use super::*;

fn check((tool, stale_file): (&str, bool)) {
    let repo = repo("json-answers");
    if stale_file {
        stale(&repo, "src/lib.rs", SOURCE);
    }
    let (name, args) = match tool {
        "grep" => ("grep", json!({"pattern":"marker", "json":true})),
        "suspects" => ("suspects", json!({"format":"json"})),
        _ => panic!("unknown tool {tool}"),
    };
    let result = repo.call(name, args);
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    let value: Value = serde_json::from_str(text).unwrap();
    assert!(text.ends_with('}'), "{text}");
    assert_eq!(value["indexState"], json!([{"folder":repo.root(), "revision":null, "writes":1}]));
    if stale_file {
        assert_eq!(value["staleFiles"], json!(["src/lib.rs"]));
        assert!(text.rfind("\"staleFiles\"").unwrap() > text.rfind("\"indexState\"").unwrap(), "{text}");
    } else {
        assert!(value.get("staleFiles").is_none(), "{text}");
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check;
        grep: (("grep", false)),
        grep_stale: (("grep", true)),
        suspects: (("suspects", false)),
    );
}
