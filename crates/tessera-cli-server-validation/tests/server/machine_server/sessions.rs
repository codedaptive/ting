use super::*;

#[cfg(unix)]
pub(crate) fn maintenance_record_is_absent_from_machine_server_answers() {
    let tmp = TempDir::new("ms-maintenance-private");
    let repo = init_repo(&tmp.path.join("repo"));
    std::fs::write(tmp.path.join("maintenance.jsonl"), concat!(
        "{\"startedAt\":1,\"finishedAt\":2,\"steps\":[{\"step\":\"distinctive_maintenance_step\",",
        "\"root\":null,\"outcome\":{\"failed\":\"distinctive_step_failure\"}}],",
        "\"error\":\"distinctive_window_error\"}\n"
    )).unwrap();
    let running = crate::process::RunningDaemon(start(&tmp.path, None));
    let daemon = &running.0;
    let mut client = Client::connect(daemon, &repo, &[]);
    // A hang guard only, as `wait_until`'s: nothing here is timed, and a starved run can take tens of seconds to reply.
    client.writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let init = client.request(1, "initialize", json!({"protocolVersion":"2025-11-25", "capabilities":{}, "clientInfo":{"name":"test","version":"0"}}));
    let list = client.request(2, "tools/list", json!({}));
    let call = client.request(3, "tools/call", json!({"name":"explore", "arguments":{"projectPath":repo}}));
    assert_eq!(init["result"]["serverInfo"]["name"], json!("ccting"));
    assert_eq!(list["result"]["tools"][0]["name"], json!("explore"));
    assert_eq!(call["result"]["isError"], Value::Null);
    assert!(call["result"]["content"][0]["text"].is_string());
    for answer in [init, list, call] {
        let text = answer.to_string();
        for secret in ["distinctive_maintenance_step", "distinctive_step_failure", "distinctive_window_error"] {
            assert!(!text.contains(secret), "record leaked in {text}");
        }
    }
}

#[test]
fn a_second_client_joins_and_the_server_survives_the_first_leaving() {
    let tmp = TempDir::new("ms-join");
    let repo = init_repo(&tmp.path.join("repo"));
    let running = crate::process::RunningDaemon(start(&tmp.path, None));
    let daemon = &running.0;
    let mut first = Client::connect(daemon, &repo, &["src/app"]);
    assert_eq!(
        first.explore(1, &repo),
        json!({"root": repo, "focus": ["src/app"]})
    );
    let mut second = Client::connect(daemon, &repo, &[]);
    assert_eq!(second.explore(2, &repo), json!({"root": repo, "focus": []}));
    assert!(wait_until(|| daemon.client_count() == 2));
    // Both sessions share the server's one open project.
    assert_eq!(daemon.engine.projects.roots(), vec![repo.clone()]);
    drop(first);
    assert!(wait_until(|| daemon.client_count() == 1));
    assert_eq!(second.request(3, "ping", json!({}))["result"], json!({}));
    assert_eq!(second.explore(4, &repo)["root"], json!(repo));
}

pub(crate) fn an_idle_project_closes_and_a_released_one_closes_at_once() {
    let tmp = TempDir::new("ms-idle");
    let repo = init_repo(&tmp.path.join("repo"));
    let running = crate::process::RunningDaemon(start(&tmp.path, Some(Duration::from_millis(150))));
    let daemon = &running.0;
    let mut client = Client::connect(daemon, &repo, &[]);
    client.explore(1, &repo);
    assert_eq!(daemon.engine.projects.roots(), vec![repo.clone()]);
    assert!(
        wait_until(|| daemon.engine.projects.roots().is_empty()),
        "idle close"
    );
    client.explore(2, &repo);
    assert_eq!(daemon.engine.projects.roots().len(), 1);
    let released = client.request(3, "ccting/releaseProject", json!({"root": repo}));
    assert_eq!(released["result"], json!({"released": true}));
    assert!(daemon.engine.projects.roots().is_empty());
}

pub(crate) fn stop_closes_every_client_and_removes_the_lock_and_socket() {
    let tmp = TempDir::new("ms-stop");
    let repo = init_repo(&tmp.path.join("repo"));
    let running = crate::process::RunningDaemon(start(&tmp.path, None));
    let daemon = &running.0;
    let mut client = Client::connect(daemon, &repo, &[]);
    client.explore(1, &repo);
    daemon.stop();
    let mut rest = String::new();
    assert_eq!(client.reader.read_line(&mut rest).unwrap(), 0);
    assert!(!tmp.path.join("server.pid").exists());
    assert!(!daemon.socket_path.exists());
    assert!(daemon.engine.projects.roots().is_empty());
}
