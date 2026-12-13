use super::*;

pub(super) fn run_case(case: &str) {
    let repo = BlastRepo::new(case);
    repo.write("src/x.rs", "pub fn x() {}\n");
    repo.write("src/y.rs", "pub fn y() { x(); }\n");
    repo.commit("pin-old");
    let old = repo.head();
    repo.write("src/x.rs", "pub fn x() {}\npub fn only_pin() {}\n");
    repo.commit("pin");
    let pin = repo.head();
    let db = database_path(&repo.root);
    let vcs = GitVcs::default();
    let options = IndexOptions {
        git: if matches!(case, "mid_sync_no_revision" | "cold_no_revision") { None } else { Some(&vcs) },
        threads: 1,
        ..IndexOptions::default()
    };
    let store = Store::open_writer(&db).unwrap();
    let mut search = SearchWriter::open(&db).unwrap();
    assert!(index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    drop(search);
    repo.git(&["checkout", "--detach", &old]);

    if matches!(case, "mid_sync_recorded" | "mid_sync_no_revision") {
        let store = Store::open_writer(&db).unwrap();
        sync_repo(&repo.root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        if case == "mid_sync_recorded" {
            store.set_metadata(INDEXED_AT_COMMIT_KEY, &pin, 1000).unwrap();
        }
        store.set_metadata(INDEX_INCOMPLETE_KEY, "1", 1000).unwrap();
        store.close().unwrap();
    }

    if case == "explore_not_in_index" {
        repo.write("src/untracked.rs", "pub fn untracked() {}\n");
    }
    let query = match case {
        "explore_miss" => "no_such_thing_anywhere",
        "explore_not_in_index" => "src/untracked.rs",
        _ => "src/x.rs",
    };
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: repo.root.clone(),
        focus: vec![],
        args: json!({"query": query}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: repo.root.clone(), root: repo.root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let sync = CheckoutSync { calls: Mutex::new(Vec::new()), catch_up: case == "caught_up" };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
    let registry = tool_registry();
    let result = registry.get("explore").unwrap().call_in_session(&call, &session).unwrap();
    let text = &result.content[0].text;
    assert!(!result.is_error, "{case}: {text}");
    let calls = sync.calls.lock().unwrap();
    if case == "mid_sync_no_revision" {
        assert!(calls.is_empty(), "{case}: {calls:?}\n{text}");
    } else {
        assert_eq!(*calls, [repo.root.clone()], "{case}: {text}");
    }
    assert!(!text.lines().any(|line| line.contains("only_pin")), "{case}: {text}");
    if matches!(case, "cannot_wait" | "cold_no_revision") {
        assert!(text.contains("source omitted"), "{case}: {text}");
        assert!(!text.lines().any(|line| line.ends_with("pub fn x() {}")), "{case}: {text}");
    }
    // Rules 53 and 55: the completeness line (rule 56's incomplete index) comes first, then `Stale:`, `Folder:` and `Index:`.
    let unfinished = "\nMay be missing edges: the index's last build or sync did not finish\n";
    let tail = match case {
        "caught_up" => format!("\n\nIndex: {old} write 2"),
        "cannot_wait" => format!("\n\nStale: src/x.rs\nFolder: {old}\nIndex: {pin} write 1"),
        "cold_no_revision" => "\n\nStale: src/x.rs\nIndex: no revision write 1".to_owned(),
        "mid_sync_recorded" => format!("{unfinished}Stale: src/x.rs\nFolder: {old}\nIndex: {pin} write 2"),
        "mid_sync_no_revision" => format!("{unfinished}Index: no revision write 2"),
        "explore_miss" | "explore_not_in_index" => format!("\n\nFolder: {old}\nIndex: {pin} write 1"),
        _ => unreachable!(),
    };
    if matches!(case, "caught_up" | "mid_sync_no_revision" | "cold_no_revision") {
        assert!(!text.lines().any(|line| line.starts_with("Folder:")), "{case}: {text}");
    }
    assert!(text.ends_with(&tail), "{case}: expected tail {tail:?}\nactual text:\n{text}");
}
