use super::*;

pub(super) fn run_case(case: &str) {
    let repo = BlastRepo::new(case);
    repo.write("src/x.rs", "pub fn x() {}\n");
    repo.write("src/y.rs", "pub fn y() {}\n");
    repo.commit("old");
    let old = repo.head();
    repo.write("src/x.rs", "pub fn x() {}\npub fn only_pin() {}\n");
    repo.commit("pin");
    let pin = repo.head();
    let db = database_path(&repo.root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
    let mut search = SearchWriter::open(&db).unwrap();
    assert!(index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    drop(search);
    if case == "symbol_no_revision_folder" {
        repo.git(&["checkout", "--orphan", "unborn"]);
    } else {
        repo.git(&["checkout", "--detach", &old]);
    }

    let symbol_tool = case.starts_with("symbol_");
    let changed = case.contains("changed_file") && !case.contains("unchanged_file");
    let catch_up = case.ends_with("caught_up");
    if case == "node_file_not_in_index" {
        repo.write("src/untracked.rs", "pub fn untracked() {}\n");
    }
    let args = match case {
        "node_not_found_include_code" => json!({"symbol": "no_such_fn", "includeCode": true}),
        "node_file_not_in_index" => json!({"file": "src/untracked.rs"}),
        "node_symbols_only_none" => json!({"file": "src/y.rs", "symbolsOnly": true}),
        "node_without_include_code_none" => json!({"symbol": "y"}),
        "symbol_miss" => json!({"symbol": "no_such_fn"}),
        _ if symbol_tool => json!({"symbol": if changed { "src/x.rs::x" } else { "src/y.rs::y" }}),
        _ => json!({"symbol": if changed { "x" } else { "y" }, "includeCode": true}),
    };
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: repo.root.clone(), focus: vec![],
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: repo.root.clone(), root: repo.root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let sync = CheckoutSync { calls: Mutex::new(Vec::new()), catch_up };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
    let registry = tool_registry();
    let tool = if symbol_tool { "symbol" } else { "node" };
    let result = registry.get(tool).unwrap().call_in_session(&call, &session).unwrap();
    let text = &result.content[0].text;
    assert!(!result.is_error, "{case}: {text}");
    if matches!(case, "node_symbols_only_none" | "node_without_include_code_none") {
        assert!(sync.calls.lock().unwrap().is_empty(), "{case}: {text}");
        assert!(!text.lines().any(|line| line.starts_with("Folder:")), "{case}: {text}");
        return;
    }
    assert_eq!(*sync.calls.lock().unwrap(), [repo.root.clone()], "{case}: {text}");

    if symbol_tool {
        let answer: Value = serde_json::from_str(text).unwrap();
        let state = &answer["indexState"][0];
        assert_eq!(state["revision"], json!(if catch_up { &old } else { &pin }), "{case}: {text}");
        assert_eq!(state["writes"], if catch_up { 2 } else { 1 }, "{case}: {text}");
        if catch_up {
            assert!(answer.get("folderRevision").is_none(), "{case}: {text}");
        } else {
            let expected = if case == "symbol_no_revision_folder" { Value::Null } else { json!(old) };
            assert_eq!(answer.get("folderRevision"), Some(&expected), "{case}: {text}");
            let index_pos = text.find("\"indexState\"").unwrap();
            let folder_pos = text.find("\"folderRevision\"").unwrap();
            let after_state = &text[index_pos..folder_pos];
            // A top-level key opens a line at two spaces; `indexState`'s own members sit deeper. None between the
            // two keys means `folderRevision` comes right after `indexState` (rules 53 and 55).
            assert!(!after_state.contains("\n  \""), "{case}: {text}");
            if changed {
                assert_eq!(answer["staleFiles"], json!(["src/x.rs"]), "{case}: {text}");
                assert!(text.find("\"staleFiles\"").unwrap() > folder_pos, "{case}: {text}");
                assert_eq!(answer["stale"], true, "{case}: {text}");
                assert!(answer.get("source").is_none(), "{case}: {text}");
            } else {
                assert!(answer.get("staleFiles").is_none(), "{case}: {text}");
            }
        }
    } else {
        let tail = if catch_up {
            format!("\n\nIndex: {old} write 2")
        } else if changed {
            format!("\n\nStale: src/x.rs\nFolder: {old}\nIndex: {pin} write 1")
        } else {
            format!("\n\nFolder: {old}\nIndex: {pin} write 1")
        };
        assert!(text.ends_with(&tail), "{case}: expected {tail:?}\n{text}");
        if catch_up {
            assert!(!text.lines().any(|line| line.starts_with("Folder:")), "{case}: {text}");
        }
    }
}
