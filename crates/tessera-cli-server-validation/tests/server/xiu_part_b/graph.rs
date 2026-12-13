use super::*;

pub(super) fn references(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture(false);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "references",
        json!({"symbol": symbol}),
        &["references", symbol],
    );
    if !found {
        missed(&value, &text, symbol);
        return;
    }
    assert_eq!(value["id"], "src/a.rs::double");
    let places = value["places"].as_array().unwrap();
    assert!(
        places
            .iter()
            .any(|p| p["file"] == "src/a.rs" && p["line"] == 1 && p["kind"] == "definition"),
        "{value}"
    );
    assert!(
        places.iter().any(|p| p["file"] == "src/lib.rs"
            && p["line"] == 4
            && p["kind"] == "use"
            && p["verified"] == false),
        "{value}"
    );
    let files = value["files"].as_array().unwrap();
    assert!(files.iter().any(|f| f["file"] == "src/a.rs"));
    assert!(files.iter().any(|f| f["file"] == "src/lib.rs"));
    assert_completeness(&value, &text, Some(name_only()));
    assert_eq!(text.lines().next(), Some("src/a.rs::double"));
    assert!(text.lines().any(|line| line == "Files:"));
}

pub(super) fn reachable(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture(false);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "reachable",
        json!({"symbol": symbol}),
        &["reachable", symbol],
    );
    if !found {
        missed(&value, &text, symbol);
        return;
    }
    assert_eq!(value["id"], "src/a.rs::double");
    assert_completeness(&value, &text, Some(name_only()));
    assert_eq!(value["reached"], true);
    assert!(
        value["by"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["id"] == "src/lib.rs::caller" && entry["kind"] == "call"),
        "{value}"
    );
    assert_eq!(text.lines().next(), Some("src/a.rs::double"));
    assert_eq!(text.lines().nth(1), Some("reached: true"));
}

pub(super) fn orphaned_by(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture(false);
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(
        &server,
        root,
        "orphaned_by",
        json!({"symbols": [symbol]}),
        &["orphaned-by", symbol],
    );
    if !found {
        missed(&value, &text, symbol);
        assert!(value.get("orphaned").is_none());
        return;
    }
    assert_completeness(&value, &text, Some(complete()));
    assert_eq!(value["ids"], json!(["src/lib.rs::owner"]));
    assert!(
        value["orphaned"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == "src/lib.rs::helper"),
        "{value}"
    );
    assert_eq!(text.lines().next(), Some("Set:"));
    assert_eq!(text.lines().nth(1), Some("  src/lib.rs::owner"));
}
