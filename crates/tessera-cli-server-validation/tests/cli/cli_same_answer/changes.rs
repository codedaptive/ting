use super::*;

pub(crate) fn zit_cli_impact_gives_the_mcp_impact_answer() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = settled_server(project.root());
    let args = json!({"symbol": "beta", "format": "json", "depth": 2});
    let mcp = handle_impact(&project.open(), args.as_object().unwrap(), None);
    assert!(!mcp.is_error, "{mcp:?}");
    let output = run(&server, project.root(), &["impact", "beta", "--depth", "2", "--json"]);
    assert_eq!(masked_json(&output), masked_json(&mcp.content[0].text));
    let value: Value = serde_json::from_str(&output).unwrap();
    assert!(!value["indexState"].as_array().unwrap().is_empty());
    let alpha = value["affected"].as_array().unwrap().iter().find(|entry| entry["name"] == "alpha").unwrap();
    assert_eq!(alpha["uncertainPath"], true);
    let edge = value["definitions"][0]["edges"].as_array().unwrap().iter().find(|edge| edge["source"] == "alpha").unwrap();
    assert_eq!(edge["confidence"], 0.5);
    assert_eq!(edge["nameOnly"], true);

    let args = json!({"symbol": "beta", "depth": 2});
    let mcp = handle_impact(&project.open(), args.as_object().unwrap(), None);
    assert!(!mcp.is_error, "{mcp:?}");
    let text = run(&server, project.root(), &["impact", "beta", "--depth", "2"]);
    assert!(text.starts_with("\nImpact of changing \"beta\""), "{text:?}");
    assert!(text.lines().any(|line| line.contains("alpha") && line.contains(" [reached only through uncertain edges]")), "{text:?}");
    assert_footer(&text);
    assert_eq!(completeness_line(&text), completeness_line(&mcp.content[0].text));

    let nan_json = run(&server, project.root(), &["impact", "beta", "--depth", "abc", "-j"]);
    let args = json!({"symbol": "beta", "format": "json", "depth": 2});
    let expected = handle_impact(&project.open(), args.as_object().unwrap(), None);
    assert!(!expected.is_error, "{expected:?}");
    assert_eq!(masked_json(&nan_json), masked_json(&expected.content[0].text));
    let value: Value = serde_json::from_str(&nan_json).unwrap();
    let mut entries: Vec<_> = value["affected"].as_array().unwrap().iter()
        .map(|v| (v["name"].as_str().unwrap(), v["filePath"].as_str().unwrap()))
        .collect();
    entries.sort_unstable();
    assert_eq!(entries, [
        ("alpha", "src/a.ts"), ("beta", "src/b.ts"), ("test_beta", "src/b.test.ts"),
    ]);
    let nan_text = run(&server, project.root(), &["impact", "beta", "--depth", "abc"]);
    let mut text_entries = Vec::new();
    let mut file = "";
    for line in nan_text.lines() {
        if line.starts_with("src/") {
            file = line;
        }
        if let Some(rest) = line.strip_prefix("  function    ") {
            text_entries.push((rest.split(':').next().unwrap(), file));
        }
    }
    text_entries.sort_unstable();
    assert_eq!(text_entries, entries);
}

pub(crate) fn zit_cli_affected_says_its_basis_completeness_and_marks() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = settled_server(project.root());
    let text = run(&server, project.root(), &["affected", "src/b.ts"]);
    assert_eq!(text.lines().next().unwrap(), "Tests reached through the code graph, not tests shown to cover the change.");
    assert!(text.lines().any(|line| line.contains("src/b.test.ts") && line.contains(" [reached only through uncertain edges]")), "{text:?}");
    assert_footer(&text);

    let output = run(&server, project.root(), &["affected", "src/b.ts", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["basis"], "graph-reachability");
    assert_eq!(value["completeness"]["complete"], false);
    assert!(has_name_only(&value), "{value}");
    assert!(!value["indexState"].as_array().unwrap().is_empty());
    assert_eq!(value["affectedTests"], json!(["src/b.test.ts"]));
    assert_eq!(value["uncertainTests"], json!(["src/b.test.ts"]));
    let keys: Vec<_> = value.as_object().unwrap().keys().map(String::as_str).collect();
    let affected = keys.iter().position(|key| *key == "affectedTests").unwrap();
    assert_eq!(keys[affected + 1], "uncertainTests");
    let output = server.command(project.root())
        .args(["affected", "src/b.ts", "--quiet"])
        .output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "src/b.test.ts\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    let lines: Vec<_> = stderr.lines().collect();
    assert_eq!(lines[0], "Reached only through uncertain edges: src/b.test.ts");
    assert_eq!(lines[1], completeness_line(&text));
    assert!(lines[2].starts_with("Index: "), "{stderr}");
    assert_eq!(lines.len(), 3, "{stderr}");

    let output = run(&server, project.root(), &["affected", "src/a.ts", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["affectedTests"], json!([]));
    assert!(value.get("uncertainTests").is_none(), "{value}");
}
