use super::*;

pub(crate) fn zit_cli_callees_gives_the_mcp_state_footer() {
    let _slot = process_slot(false);
    let project = fixture();
    // Settled: its first `callees` would otherwise hold the root and race the catch-up it queues.
    let server = settled_server(project.root());
    let args = json!({"symbol": "alpha"});
    let mcp = handle_callees(&project.open(), args.as_object().unwrap(), None);
    assert!(!mcp.is_error, "{mcp:?}");
    let cli = run(&server, project.root(), &["callees", "alpha"]);
    assert!(!cli.lines().any(|line| {
        line == "Complete." || line.starts_with("May be missing edges: ")
    }), "{cli}");
    let end = cli.rsplit_once("\n\n").unwrap().1;
    let mcp_end = mcp.content[0].text.rsplit_once("\n\n").unwrap().1;
    assert_eq!(masked(end).trim(), masked(mcp_end).trim());
    assert!(end.lines().any(|line| line.starts_with("Index: ")), "{cli}");
    assert!(end.lines().all(|line| {
        line.starts_with("Stale: ") || line.starts_with("Index: ")
    }), "{cli}");
    let cli_json = run(&server, project.root(), &["callees", "alpha", "-j"]);
    let value: Value = serde_json::from_str(&cli_json).unwrap();
    assert!(!value["indexState"].as_array().unwrap().is_empty(), "{value}");
    let impact_args = json!({"symbol": "alpha", "format": "json"});
    let state_answer = handle_impact(&project.open(), impact_args.as_object().unwrap(), None);
    assert!(!state_answer.is_error, "{state_answer:?}");
    let mcp_state: Value = serde_json::from_str(&state_answer.content[0].text).unwrap();
    assert_eq!(value["indexState"], mcp_state["indexState"]);

    let missing = run(&server, project.root(), &["callees", "missing_symbol"]);
    let (message, end) = missing.split_once("\n\n").unwrap();
    assert!(message.contains("not found"), "{missing}");
    assert!(end.starts_with("Index: "), "{missing}");
    let missing_json = run(&server, project.root(), &["callees", "missing_symbol", "-j"]);
    let value: Value = serde_json::from_str(&missing_json).unwrap();
    assert_eq!(value["message"], message);
    assert_eq!(value["indexState"], mcp_state["indexState"]);
    assert_eq!(value.as_object().unwrap().len(), 2, "{value}");
}

pub(crate) fn zit_cli_callers_missing_symbol_is_json() {
    let _slot = process_slot(false);
    let project = fixture();
    // Settled, so the catch-up's unfinished mark is not in the answer's state.
    let server = settled_server(project.root());
    let output = run(&server, project.root(), &["callers", "missing_symbol", "-j"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["message", "completeness", "indexState"], "{value}");
    assert!(value["message"].as_str().unwrap().contains("not found"), "{value}");
    // Rule 46 on this fixture: no reference named the symbol, no file failed to parse, the index
    // settled and the not-found answer uses no file, so no reason applies.
    assert_eq!(value["completeness"], json!({"complete": true, "reasons": []}), "{value}");
    let layers = value["indexState"].as_array().unwrap();
    assert!(!layers.is_empty(), "{value}");
    for layer in layers {
        let keys: Vec<&str> = layer.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["folder", "revision", "writes"], "{layer}");
        assert!(layer["writes"].is_u64(), "{layer}");
    }
}

pub(crate) fn zit_cli_implementations_missing_symbol_has_index_footer() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = Server::outside_root();
    let output = run(&server, project.root(), &["implementations", "missing_symbol"]);
    let (line, footer) = output.split_once("\n\n").unwrap();
    assert!(line.contains("not found"), "{output}");
    assert!(footer.starts_with("Index: "), "{output}");
    assert!(footer.ends_with('\n'), "{output}");
    let output = run(&server, project.root(), &["implementations", "missing_symbol", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert!(value["message"].as_str().unwrap().contains("not found"), "{value}");
    assert!(!value["indexState"].as_array().unwrap().is_empty(), "{value}");
    assert_eq!(value.as_object().unwrap().len(), 2, "{value}");
}

pub(crate) fn zit_cli_callers_gives_the_mcp_callers_completeness() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = settled_server(project.root());
    let args = json!({"symbol": "beta"});
    let mcp = handle_callers(&project.open(), args.as_object().unwrap(), None);
    assert!(!mcp.is_error, "{mcp:?}");
    let expected = completeness_line(&mcp.content[0].text);
    let text = run(&server, project.root(), &["callers", "beta"]);
    assert_footer(&text);
    assert_eq!(completeness_line(&text), expected);

    let output = run(&server, project.root(), &["callers", "beta", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["completeness"]["complete"], false);
    assert!(has_name_only(&value), "{value}");
    let details: Vec<_> = value["completeness"]["reasons"].as_array().unwrap().iter()
        .map(|reason| reason["detail"].as_str().unwrap()).collect();
    assert_eq!(format!("May be missing edges: {}", details.join("; ")), expected);
    assert!(!value["indexState"].as_array().unwrap().is_empty());
    assert!(value.get("staleFiles").is_none());
    let keys: Vec<_> = output.lines().filter_map(|line| line.strip_prefix("  \"")?.split_once('\"').map(|(key, _)| key)).collect();
    assert!(keys.ends_with(&["completeness", "indexState"]), "{output}");
}
