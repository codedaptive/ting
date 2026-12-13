use super::*;

pub(crate) fn rit_a_session_through_the_server_answers_status_and_files_from_the_index() {
    let tmp = TempDir::new("serve-real");
    let repo = indexed_repo(&tmp.path.join("repo"));
    let state = tmp.path.join("state");
    let env = ServeEnv {
        state_dir: Some(state.display().to_string()),
        no_watchdog: Some("1".into()),
        ..ServeEnv::default()
    };
    let mut session = Session::start(&repo, env);

    let status = session.call_text(1, "status", json!({"projectPath": repo}));
    assert!(status.starts_with("**Ting Status**\n"), "{status}");
    assert!(status.contains("\n**Files indexed:** 2\n"), "{status}");

    let files = session.call_text(
        2,
        "files",
        json!({"projectPath": repo, "format": "flat"}),
    );
    assert!(files.starts_with("**Files (2)**\n"), "{files}");
    assert!(files.contains("- src/app/main.ts ("), "{files}");
    assert!(files.contains("- src/lib.rs ("), "{files}");

    session.close();
}

pub(crate) fn rit_maintenance_record_is_absent_from_real_tool_answers() {
    // A hang guard only: the session should answer without waiting for a timer.
    let (done, completed) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let tmp = TempDir::new("serve-real-maintenance-private");
        let repo = indexed_repo(&tmp.path.join("repo"));
        let state = tmp.path.join("state");
        std::fs::create_dir_all(&state).unwrap();
        let record = concat!(
            "{\"startedAt\":1,\"finishedAt\":2,\"steps\":[{\"step\":\"distinctive_maintenance_step\",",
            "\"root\":null,\"outcome\":{\"failed\":\"distinctive_step_failure\"}}],",
            "\"error\":\"distinctive_window_error\"}\n"
        );
        std::fs::write(state.join("maintenance.jsonl"), record).unwrap();
        std::fs::write(repo.join("maintenance.jsonl"), record).unwrap();
        let env = ServeEnv {
            state_dir: Some(state.display().to_string()),
            no_watchdog: Some("1".into()),
            ..ServeEnv::default()
        };
        let mut session = Session::start(&repo, env);
        let requests = [
            ("tools/list", json!({})),
            ("tools/call", json!({"name":"status", "arguments":{"projectPath":repo}})),
            ("tools/call", json!({"name":"files", "arguments":{"projectPath":repo, "format":"flat"}})),
        ];
        for (index, (method, params)) in requests.into_iter().enumerate() {
            let id = index + 1;
            let request = json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params});
            writeln!(session.to_server.as_mut().unwrap(), "{request}").unwrap();
            let mut line = String::new();
            session.from_server.read_line(&mut line).unwrap();
            let answer: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(answer["id"], json!(id), "{answer}");
            assert!(answer["result"].is_object(), "{answer}");
            assert!(answer["error"].is_null(), "{answer}");
            assert_ne!(answer["result"]["isError"], json!(true), "{answer}");
            if method == "tools/list" {
                let tools = answer["result"]["tools"].as_array().unwrap();
                assert!(!tools.is_empty(), "{answer}");
            } else {
                assert!(answer["result"]["content"][0]["text"].is_string(), "{answer}");
            }
            for secret in ["distinctive_maintenance_step", "distinctive_step_failure", "distinctive_window_error"] {
                assert!(!line.contains(secret), "record leaked in {line}");
            }
        }
        session.close();
        done.send(()).unwrap();
    });
    completed.recv_timeout(Duration::from_secs(60)).expect("session did not finish");
    worker.join().unwrap();
}
