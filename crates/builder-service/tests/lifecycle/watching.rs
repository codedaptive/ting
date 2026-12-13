use super::*;
use std::time::Instant;

fn has_node(root: &std::path::Path, file: &str, name: &str) -> bool {
    let store = Store::open_reader(&database_path_in(root, None)).unwrap();
    store.nodes_by_file(file).unwrap().iter().any(|n| n.name == name)
}

#[test]
fn cold_build_and_queued_path_sync_share_the_projects_excludes() {
    if run_build_in_child() {
        return;
    }
    let repo = TempDir::new("edits");
    fs::create_dir(repo.join("gen")).unwrap();
    fs::write(repo.join("gen/b.rs"), "pub fn ignored() {}").unwrap();
    fs::write(repo.join("a.rs"), "pub fn before() {}").unwrap();
    fs::write(repo.join("ccting.json"), r#"{"exclude":["gen/"]}"#).unwrap();
    let path = repo.to_str().unwrap();
    let service = Service::start();
    let request = json!({"op":"ensure","id":1,"projectPath":path});
    assert_eq!(service.request(request.clone())["kind"], "building");
    let limit = Instant::now() + Duration::from_secs(12);
    loop {
        let job = service.jobs.recv_timeout(limit.saturating_duration_since(Instant::now())).unwrap();
        if job.contains(" job end cold-build ") {
            assert!(job.ends_with(" ok"), "{job}");
            break;
        }
    }
    assert!(has_node(&repo, "a.rs", "before"));
    assert!(!has_node(&repo, "gen/b.rs", "ignored"));
    assert_eq!(service.request(request)["kind"], "ready");
    service.request(json!({"op":"caughtUp","id":2,"root":path}));
    assert!(service.builder.freshness(&repo).unwrap().watching);
    fs::write(repo.join("gen/b.rs"), "pub fn still_ignored() {}").unwrap();
    fs::write(repo.join("a.rs"), "pub fn after() {}").unwrap();
    let result = service.request(json!({
        "id":3, "op":"syncPaths", "root":path, "paths":["gen/b.rs", "./a.rs", "a.rs"]
    }));
    assert_eq!(result["accepted"], json!(["a.rs"]));
    assert_eq!(result["refused"], json!([{"path":"gen/b.rs", "reason":"ignored"}]));
    assert!(service.jobs.try_iter().any(|line| line.contains(" job end watch-sync ") && line.ends_with(" ok")));
    assert!(has_node(&repo, "a.rs", "after"));
    assert!(!has_node(&repo, "gen/b.rs", "still_ignored"));
}
