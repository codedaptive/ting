use super::*;

pub(super) fn zit_unset_cli_folder_ignores_the_servers_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(false);
    let server = fixture.start_with_folder(Some(".srv"));
    let output = cli_with_folder(&server, &fixture.root, &["status", "-j"], None);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["indexPath"], json!(fixture.root.join(DEFAULT_INDEX_DIR)), "{status}");
    assert_eq!(status["initialized"], true, "{status}");
    assert_eq!(status["fileCount"], 2, "{status}");
}

pub(super) fn zit_tool_call_answers_from_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let answer = cli(&server, &fixture.root, &["explore", "customOnly"]);
    assert!(answer.contains("custom_only.ts"), "{answer}");
    assert!(!answer.contains("default_only.ts"), "{answer}");
}

pub(super) fn zit_status_uses_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let output = cli(&server, &fixture.root, &["status", "-j"]);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["indexPath"], json!(fixture.root.join(".custom")), "{status}");
    assert_eq!(status["fileCount"], 3, "{status}");
}

pub(super) fn zit_files_uses_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let files = cli(&server, &fixture.root, &["files"]);
    assert!(files.contains("custom_only.ts"), "{files}");
    assert!(!files.contains("default_only.ts"), "{files}");
}

pub(super) fn zit_status_missing_cli_folder_is_not_initialized() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(false);
    let server = fixture.start();
    let output = cli(&server, &fixture.root, &["status", "-j"]);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["initialized"], false, "{status}");
    assert_eq!(status["indexPath"], json!(fixture.root.join(".custom")), "{status}");
}

pub(super) fn zit_mcp_keeps_server_folder_after_cli_override() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    cli(&server, &fixture.root, &["files"]);
    let lock: Value = serde_json::from_slice(&std::fs::read(server.state.join("server.pid")).unwrap()).unwrap();
    let mut writer = UnixStream::connect(lock["socketPath"].as_str().unwrap()).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "launchDir": fixture.root, "focus": [], "tools": ""})).unwrap();
    writeln!(writer, "{}", json!({"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{"name":"files", "arguments":{"projectPath":fixture.root, "format":"flat"}}})).unwrap();
    line.clear();
    reader.read_line(&mut line).unwrap();
    let answer: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(answer["id"], 1, "{answer}");
    assert_ne!(answer["result"]["isError"], true, "{answer}");
    let files = answer["result"]["content"][0]["text"].as_str().unwrap();
    assert!(files.contains("default_only.ts"), "{files}");
    assert!(!files.contains("custom_only.ts"), "{files}");
}

/// `status` reads the rebuild lock of the CLI's folder: this process (live, not the server) holding `rebuild.pid` in
/// `.custom` is a rebuild there, and holding it in the default folder only is none.
pub(super) fn zit_status_reports_a_rebuild_in_the_cli_folder() {
    let _slot = process_slot(false);
    let mut fixture = Fixture::new(true);
    let server = fixture.start();
    let rebuild = |fixture: &Fixture| -> Value {
        let status: Value = serde_json::from_str(&cli(&server, &fixture.root, &["status", "-j"])).unwrap();
        status["rebuildInProgress"].clone()
    };
    let custom = hold(&fixture.root, ".custom", REBUILD_LOCK_FILE);
    fixture.locks.push(custom.clone());
    assert_eq!(rebuild(&fixture), true);
    release_writer_lock_at_path(&custom);
    let default = hold(&fixture.root, DEFAULT_INDEX_DIR, REBUILD_LOCK_FILE);
    fixture.locks.push(default);
    assert_eq!(rebuild(&fixture), false);
}
