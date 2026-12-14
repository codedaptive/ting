use super::*;

pub(super) fn unheld_count((case, expected): (&str, NotIndexedCounts)) {
    let dir = TempDir::new("unheld-paths");
    if case != "none" {
        init_git(&dir.path);
        std::fs::write(dir.path.join("outside/notes.md"), "notes\n").unwrap();
        git(&dir.path, &["add", "outside/notes.md"]);
        git(&dir.path, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "add notes"]);
    }
    match case {
        "git-sparse" => git(&dir.path, &["sparse-checkout", "set", "inside"]),
        "git-all" => git(&dir.path, &["sparse-checkout", "set", "inside", "outside"]),
        "jj-sparse" => tree_state(&dir.path, &jj_field(3, &jj_field(1, b"inside"))),
        "jj-all" => tree_state(&dir.path, &jj_field(3, &jj_field(1, b""))),
        _ => {}
    }
    assert_eq!(unheld_path_counts(&shared_git::default_vcs(), &source_files::DiskSource, &dir.path), expected, "{case}");
}

pub(super) fn callers_unheld(partial: bool) {
    let fixture = project(partial);
    let args = json!({"symbol": "alpha"}).as_object().unwrap().clone();
    let result = handle_callers(&fixture.open(), &args, None);
    assert!(!result.is_error, "{:?}", result.content);
    let line = if partial {
        "May be missing edges: 1 file not in the index; 1 file differs on disk from the index: inside/a.rs"
    } else {
        "May be missing edges: 1 file differs on disk from the index: inside/a.rs"
    };
    assert!(result.content[0].text.ends_with(&format!("\n\n{line}\nStale: inside/a.rs\nIndex: no revision write 1")), "{}", result.content[0].text);
}

pub(super) fn zit_callers_missing_unheld_sparse() {
    let fixture = project(true);
    let args = json!({"symbol":"zzzqqq"});
    let result = handle_callers(&fixture.open(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    assert_eq!(result.content[0].text, concat!(
        "No symbol \"zzzqqq\" found in the index\n\n",
        "May be missing edges: 1 file not in the index\nIndex: no revision write 1"
    ));
}

pub(super) fn zit_orphans_unheld_sparse() {
    let fixture = project(true);
    let args = json!({"base":"HEAD"});
    let result = ::cli_registry::tool_registry::orphans::handle_orphans(
        &fixture.open(), args.as_object().unwrap(), None,
    );
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.lines().any(|line| line == "May be missing edges: 1 file not in the index"), "{text}");
}

pub(super) fn zit_reachable_sparse_shape_follows_index_state() {
    let fixture = project(false);
    let p = fixture.open();
    assert!(!is_partial_index(&p));
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);

    let args = json!({"symbol":"alpha", "format":"json"});
    let result = ::cli_registry::tool_registry::orphans::answer(
        ::tool_orphans::handlers::reachable::answer_reachable,
        &p, args.as_object().unwrap(), None,
    );
    assert!(!result.is_error, "{:?}", result.content);
    let value: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["from_outside"], false, "{value}");
}

pub(super) fn zit_reachable_keeps_a_pending_store_error() {
    let fixture = project(false);
    let p = fixture.open();
    p.graph().record_error(::store::StoreError::ReadOnly);
    let args = json!({"symbol":"alpha", "format":"json"});
    let result = ::cli_registry::tool_registry::orphans::answer(
        ::tool_orphans::handlers::reachable::answer_reachable,
        &p, args.as_object().unwrap(), None,
    );
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(
        result.content[0].text.contains("Error: Tool execution failed: the index was opened for reading; writes need the builder"),
        "{}", result.content[0].text
    );
}

pub(super) fn zit_reachable_unheld_sparse() {
    let fixture = project(true);
    let args = json!({"symbol":"alpha", "format":"json"});
    let result = ::cli_registry::tool_registry::orphans::answer(
        ::tool_orphans::handlers::reachable::answer_reachable,
        &fixture.open(), args.as_object().unwrap(), None,
    );
    assert!(!result.is_error, "{:?}", result.content);
    let value: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert!(value["completeness"]["reasons"].as_array().unwrap().contains(&json!({
        "kind":"not-indexed", "detail":"1 file not in the index"
    })), "{value}");
}
