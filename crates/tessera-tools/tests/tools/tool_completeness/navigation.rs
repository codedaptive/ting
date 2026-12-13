use super::*;

pub(super) fn callers_completeness() {
    let repo = IndexedRepo::new("completeness-callers", &[("src/lib.rs", SOURCE), ("src/unresolved.rs", UNRESOLVED), ("a.ts", NAME_TARGET), ("z.ts", NAME_CALLER)]);
    let project = repo.project();
    assert_eq!(project.graph().store().failed_references_named(&["never_defined"]).unwrap().len(), 1);
    let mut failures = Vec::new();
    for (label, args, prefix, line) in [
        ("complete", json!({"symbol":"target"}), "", "Complete."),
        ("empty", json!({"symbol":"lonely"}), "No callers found in the index for \"lonely\"", "Complete."),
        ("inherent", json!({"symbol":"Widget::action"}), "", "Complete."),
        ("dynamic", json!({"symbol":"Widget::speak"}), "", "May be missing edges: dynamic dispatch can reach speak"),
        ("unresolved", json!({"symbol":"LiteralStrategy::is_match"}), "", "May be missing edges: 3 unresolved references named is_match"),
        ("missing unresolved", json!({"symbol":"never_defined"}), "No symbol \"never_defined\" found in the index", "May be missing edges: 1 unresolved reference named never_defined"),
        ("missing qualified unresolved", json!({"symbol":"LiteralStrategy::never_defined"}), "No symbol \"LiteralStrategy::never_defined\" found in the index", "May be missing edges: 1 unresolved reference named LiteralStrategy::never_defined"),
        ("limit", json!({"symbol":"target", "limit":1}), "", "May be missing edges: cut short by the limit of 1"),
        ("name-only", json!({"symbol":"crossTarget"}), "", "May be missing edges: 1 edge bound by name only"),
        ("name-only cut", json!({"symbol":"crossTarget", "limit":1}), "", "May be missing edges: cut short by the limit of 1"),
    ] {
        let result = handle_callers(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        if label == "name-only cut" && (!text.contains("localCaller") || text.contains("crossCaller")) {
            failures.push(format!("{label}: expected only localCaller shown; got {text:?}"));
        }
        if result.is_error || !text.starts_with(prefix) || !text.ends_with(&format!("\n\n{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected prefix {prefix:?}, completeness {line:?} and index state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

pub(super) fn impact_completeness() {
    let repo = IndexedRepo::new("completeness-impact", &[("src/lib.rs", SOURCE), ("src/unresolved.rs", UNRESOLVED), ("a.ts", NAME_TARGET), ("z.ts", NAME_CALLER), ("outside/other.rs", "pub fn outside() {}\n")]);
    let project = repo.project();
    let mut failures = Vec::new();
    for (label, args, prefix, line) in [
        ("complete", json!({"symbol":"lonely"}), "", "Complete."),
        ("focus-empty", json!({"symbol":"outside", "__cgSessionFocus":["src"]}), "No impact found in the index for \"outside\"", "Complete."),
        ("name-only", json!({"symbol":"crossTarget"}), "", "May be missing edges: 1 edge bound by name only"),
        ("depth", json!({"symbol":"target", "depth":1}), "", "May be missing edges: cut short by depth 1"),
        ("inherent", json!({"symbol":"Widget::action"}), "", "Complete."),
        ("dynamic", json!({"symbol":"Widget::speak"}), "", "May be missing edges: dynamic dispatch can reach speak"),
        ("unresolved", json!({"symbol":"LiteralStrategy::is_match"}), "", "May be missing edges: 3 unresolved references named is_match"),
        ("missing unresolved", json!({"symbol":"never_defined"}), "No symbol \"never_defined\" found in the index", "May be missing edges: 1 unresolved reference named never_defined"),
        ("missing qualified unresolved", json!({"symbol":"LiteralStrategy::never_defined"}), "No symbol \"LiteralStrategy::never_defined\" found in the index", "May be missing edges: 1 unresolved reference named LiteralStrategy::never_defined"),
    ] {
        let result = handle_impact(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        if result.is_error || !text.starts_with(prefix) || !text.ends_with(&format!("\n\n{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected prefix {prefix:?}, completeness {line:?} and index state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

pub(super) fn missing_json_completeness() {
    let repo = IndexedRepo::new("completeness-missing-json", &[("src/unresolved.rs", UNRESOLVED)]);
    let project = repo.project();
    let mut failures = Vec::new();
    for (tool, symbol) in [
        ("callers", "never_defined"),
        ("callers", "LiteralStrategy::never_defined"),
        ("impact", "never_defined"),
        ("impact", "LiteralStrategy::never_defined"),
    ] {
        let args = json!({"symbol": symbol, "format": "json"});
        let result = match tool {
            "callers" => handle_callers(&project, args.as_object().unwrap(), None),
            _ => handle_impact(&project, args.as_object().unwrap(), None),
        };
        let text = &result.content[0].text;
        let expected = json!({"complete": false, "reasons": [{
            "kind": "unresolved", "detail": format!("1 unresolved reference named {symbol}")
        }]});
        match serde_json::from_str::<Value>(text) {
            Ok(value) if value.get("completeness") == Some(&expected) => {}
            _ => failures.push(format!("{tool}/{symbol}: expected {expected}; got {text:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
