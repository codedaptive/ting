use super::*;

#[test]
fn serve_answers_numeric_ids_and_only_logs_unaddressed_input() {
    let service = Service::start();
    let (tx, rx) = mpsc::channel();
    for line in [r#"{"op":"caughtUp","id":1,"root":"/absent"}"#, r#"{"id":2,"op":"unknown"}"#, "not json"] {
        tx.send(line.to_string()).unwrap();
    }
    drop(tx);
    service.builder.serve(rx);
    let mut replies: Vec<BuilderReply> = service
        .messages
        .try_iter()
        .filter_map(|m| match m {
            BuilderToServer::Reply(reply) => Some(reply),
            _ => None,
        })
        .collect();
    replies.sort_by_key(|r| r.id);
    assert_eq!(replies.iter().map(|r| (r.id, r.ok)).collect::<Vec<_>>(), [(1, true), (2, false)]);
    assert!(service.logs.try_iter().any(|line| line.contains("unreadable builder request")));
}

#[test]
fn init_reports_progress_and_a_second_init_preserves_the_original_index() {
    if run_build_in_child() {
        return;
    }
    let root = TempDir::new("explicit");
    fs::write(root.join("a.rs"), "pub fn first() {}").unwrap();
    let service = Service::start();
    let path = root.to_str().unwrap();
    let request = json!({"id":1,"op":"init","root":path,"folder":"alt"});
    let result = service.request(request.clone());
    assert_eq!(result["build"]["success"], true, "{result}");
    let db = database_path_in(&root, Some("alt"));
    assert!(db.with_file_name(".gitignore").exists());
    assert!(!db.with_file_name("writer.pid").exists());
    assert!(!db.with_file_name("rebuild.pid").exists());
    fs::write(root.join("a.rs"), "pub fn second() {}").unwrap();
    assert_eq!(service.request(request)["outcome"], "alreadyInitialized");
    let store = Store::open_reader(&db).unwrap();
    assert!(store.nodes_by_file("a.rs").unwrap().iter().any(|n| n.name == "first"));
}

#[test]
fn maintenance_truncates_owned_indexes_in_order_and_stop_releases_each_folder() {
    let root = TempDir::new("holds");
    let service = Service::start();
    let path = root.to_str().unwrap();
    for folder in ["first", "second"] {
        Store::open_writer(&database_path_in(&root, Some(folder))).unwrap().close().unwrap();
        assert_eq!(service.request(json!({"id":1,"op":"ensure","projectPath":path,"folder":folder}))["kind"], "ready");
        service.request(json!({"id":2,"op":"caughtUp","root":path,"folder":folder}));
    }
    let report = service.request(json!({"id":3,"op":"runMaintenance"}));
    let steps = report["steps"].as_array().unwrap();
    assert_eq!(
        steps.iter().map(|s| s["step"].as_str().unwrap()).collect::<Vec<_>>(),
        [
            "maintain-clean-up",
            "maintain-truncate-wal",
            "maintain-truncate-wal",
            "maintain-remove-gone",
            "maintain-pins"
        ]
    );
    assert!(steps[1..3].iter().all(|s| s["outcome"]["done"].is_string()), "{report}");
    service.request(json!({"id":4,"op":"release","root":path,"folder":"first"}));
    assert!(service.builder.freshness_in(&root, Some("first")).is_none());
    assert!(service.builder.freshness_in(&root, Some("second")).is_some());
    assert!(!root.join("first/writer.pid").exists());
    assert!(root.join("second/writer.pid").exists());
    service.builder.stop(Duration::from_secs(10));
    assert!(!root.join("second/writer.pid").exists());
}
