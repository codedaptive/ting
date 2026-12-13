use super::*;

pub(super) fn zit_xiu_parse_check_reports_stdin_content() {
    let _slot = process_slot(false);
    let fixture = fixture();
    let root = fixture.path.as_path();
    let server = settled_server(root);
    let path = "src/a.ts";
    for (content, parses) in [("export function ok() {}\n", true), ("export function (\n", false)] {
        let args = json!({"projectPath": root.to_str().unwrap(), "path": path, "content": content}).to_string();
        let mcp = run(&server, root, &["botlink", "call", "parse_check", &args]);
        let mcp: Value = serde_json::from_str(&mcp).unwrap();
        let output = run_with_stdin(&server, root, &["parse-check", path, "--json"], content.as_bytes());
        assert_eq!(masked_json(&output), masked_json(mcp["content"][0]["text"].as_str().unwrap()), "{content:?}");
        let value: Value = serde_json::from_str(&output).unwrap();
        let text = run_with_stdin(&server, root, &["parse-check", path], content.as_bytes());
        if parses {
            assert_eq!(value, json!({"parses": true}));
            assert_eq!(text, "src/a.ts  parses\n");
        } else {
            assert_eq!(value["parses"], false);
            let errors = value["errors"].as_array().unwrap();
            assert!(!errors.is_empty());
            let mut lines = text.lines();
            assert_eq!(lines.next(), Some("src/a.ts  does not parse"));
            assert!(lines.next().unwrap().starts_with(&format!("  {}:{}  ", errors[0]["line"], errors[0]["col"])));
        }
    }
}

pub(super) fn zit_xiu_changed_accepts_indexed_paths_and_refuses_others() {
    let _slot = process_slot(false);
    let fixture = fixture();
    let root = fixture.path.as_path();
    let server = settled_server(root);
    let output = run(&server, root, &["changed", "src/a.ts", "notes.txt", "--json"]);
    let value: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["accepted"], json!(["src/a.ts"]));
    // The Tessera wording is accepted until the tools lane changes its refusal wording to Ting.
    let refused = |reason: &str| json!([{"path": "notes.txt", "reason": reason}]);
    assert!(
        [refused("Tessera does not index this kind of file."), refused("Ting does not index this kind of file.")]
            .contains(&value["refused"]),
        "refused: {}",
        value["refused"]
    );
    assert_eq!(value["changed"], 0);
    // Every JSON answer ends with its `indexState` (server spec rule 53); `staleFiles` would follow only for a stale
    // accepted file, and `src/a.ts` was just re-read.
    let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["accepted", "refused", "changed", "indexState"]);
    let layers = value["indexState"].as_array().unwrap();
    assert_eq!(layers.len(), 1, "{value}");
    assert!(layers[0]["folder"].as_str().unwrap().ends_with(root.to_str().unwrap()), "{value}");
    assert!(layers[0]["writes"].is_u64(), "{value}");
    let args = json!({"projectPath": root.to_str().unwrap(), "paths": ["src/a.ts", "notes.txt"]}).to_string();
    let mcp = run(&server, root, &["botlink", "call", "changed", &args]);
    let mcp: Value = serde_json::from_str(&mcp).unwrap();
    assert_eq!(masked_json(&output), masked_json(mcp["content"][0]["text"].as_str().unwrap()));
}
