use super::*;
use store::schema::INDEXED_AT_COMMIT_KEY;

fn check(middle_behind: bool, json_format: bool) {
    let nodes = [node("target", NodeKind::Function, "Target", "base.rs", 1)];
    let base = TestProject::with_rows("stale-three-base", &nodes, &[], &[file("base.rs")], false);
    let middle = TempDir::new("stale-three-middle");
    let top = TempDir::new("stale-three-top");
    let writer = Store::open_writer(&database_path(base.root())).unwrap();
    writer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "base-1")], 0).unwrap();
    writer.close().unwrap();

    let middle_layer = LayeredStore::create(
        &database_path(&middle.path),
        Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
    ).unwrap();
    middle_layer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "middle-1")], 0).unwrap();
    let top_layer = LayeredStore::create(&database_path(&top.path), Box::new(middle_layer)).unwrap();
    top_layer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "top-1")], 0).unwrap();
    drop(top_layer);

    let changed = [node("later", NodeKind::Function, "Later", "later.rs", 1)];
    let changed_files = [file("later.rs")];
    let batch = StoreBatch { nodes: &changed, files: &changed_files, ..StoreBatch::default() };
    if middle_behind {
        let writer = Store::open_writer(&database_path(base.root())).unwrap();
        writer.finish_index_job(&batch, &[(INDEXED_AT_COMMIT_KEY, "base-2")], 0).unwrap();
        writer.close().unwrap();
    } else {
        let writer = LayeredStore::open(
            &database_path(&middle.path),
            Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
        ).unwrap();
        writer.finish_index_job(&batch, &[(INDEXED_AT_COMMIT_KEY, "middle-2")], 0).unwrap();
    }

    let top_folder = top.path.canonicalize().unwrap().display().to_string();
    let middle_folder = middle.path.canonicalize().unwrap().display().to_string();
    let base_folder = base.root().canonicalize().unwrap().display().to_string();
    let (folder, revision) = if middle_behind { (&middle_folder, "base-2") } else { (&top_folder, "middle-2") };
    let guidance = format!("The index layer for {folder} is being brought up to date over its base's new revision {revision}, so it has no answer yet: call again shortly.");
    let detail = format!("query not run: the index layer for {folder} is being brought up to date over its base's new revision {revision}");
    let handle = open_indexed_project_over(&top.path, &[middle.path.clone(), base.root().to_path_buf()]).unwrap();
    let call = |args: serde_json::Value| with_indexed_project(handle.as_ref(), |project| {
        tool_nav::handlers::callers::handle_callers::handle_callers(project, args.as_object().unwrap(), None)
    }).unwrap();
    let json_result = call(json!({"symbol":"Target", "format":"json"}));
    assert!(!json_result.is_error, "{}", json_result.content[0].text);
    let value: serde_json::Value = serde_json::from_str(&json_result.content[0].text).unwrap();
    let folders: Vec<_> = value["indexState"].as_array().unwrap().iter().map(|state| state["folder"].as_str().unwrap()).collect();
    assert_eq!(folders, [top_folder.as_str(), middle_folder.as_str(), base_folder.as_str()]);
    if json_format {
        assert_eq!(value["message"], guidance);
        assert_eq!(value["completeness"]["reasons"], json!([{ "kind": "not-run", "detail": detail }]));
    } else {
        let result = call(json!({"symbol":"Target"}));
        assert!(!result.is_error, "{}", result.content[0].text);
        let lines: Vec<_> = result.content[0].text.lines().collect();
        assert_eq!(lines[0], guidance);
        assert_eq!(lines[2], format!("May be missing edges: {detail}"));
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check;
        middle_behind_text: (true, false),
        middle_behind_json: (true, true),
        top_behind_text: (false, false),
        top_behind_json: (false, true),
    );
}
