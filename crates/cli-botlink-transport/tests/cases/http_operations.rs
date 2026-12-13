use super::*;

#[test]
fn a_non_local_address_exits_64_and_nothing_connects() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let port = listener.local_addr().unwrap().port();
    let (https, v6) = (format!("https://127.0.0.1:{port}"), format!("http://[::1]:{port}/mcp"));
    for (args, part) in [
        (&["ping", "--socket", url.as_str()][..], "local Unix socket"),
        (&["list", "--http", https.as_str()], "botlink talks only to the Ting server on this machine"),
        (&["ping", "--http", v6.as_str()], "botlink talks only to the Ting server on this machine"),
        (&["ping", "--http", url.as_str(), "--socket", "/tmp/s.sock"], "give at most one of them"),
    ] {
        let (code, out) = bot(&ServeEnv::default(), args, Some(Path::new("/")), "");
        assert_eq!(code, 64, "{args:?}");
        let out = out.unwrap();
        assert_eq!(out["ok"], json!(false));
        assert!(out["error"].as_str().unwrap().contains(part), "{args:?}: {out}");
    }
    let accepted = listener.accept();
    assert!(accepted.is_err(), "nothing may connect");
}

#[test]
fn zit_the_operations_over_http() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("bot-cmd-http");
    let repo = init_repo(&tmp.path.join("repo"));
    let state = tmp.path.join("state");
    let daemon = start(&state, env!("CARGO_PKG_VERSION"));
    let port = daemon.http_port.expect("the test server serves HTTP");
    let recorded = ServeEnv {
        state_dir: Some(state.display().to_string()),
        ..ServeEnv::default()
    };
    let url = format!("http://localhost:{port}/mcp");
    let ping = |endpoint: String, count: usize| {
        Some(json!({"ok": true, "transport": "http", "endpoint": endpoint, "toolCount": count, "build": env!("CARGO_PKG_VERSION")}))
    };
    for (env, args, want) in [
        (&recorded, vec!["ping", "--http"], (0, ping(format!("http://127.0.0.1:{port}/mcp"), 1))),
        (&ServeEnv::default(), vec!["ping", "--http", url.as_str()], (0, ping(url.clone(), 1))),
        (
            &recorded,
            vec!["rpc", "--http", r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#],
            (0, Some(json!({"jsonrpc": "2.0", "id": 7, "result": {}}))),
        ),
        (
            &recorded,
            vec!["rpc", "--http", r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#],
            (0, None),
        ),
        (
            &recorded,
            vec!["rpc", "--http", r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#],
            (
                1,
                Some(json!({"ok": false, "error": "botlink --http opens its own session, so an initialize frame is refused"})),
            ),
        ),
    ] {
        assert_eq!(bot(env, &args, Some(&repo), ""), want, "{args:?}");
    }
    let (code, out) = bot(&recorded, &["list", "--http"], Some(&repo), "");
    assert_eq!((code, out.unwrap()["tools"][0]["name"].clone()), (0, json!("explore")));
    let (code, out) = bot(&recorded, &["call", "explore", r#"{"projectPath":"src"}"#, "--http"], Some(&repo), "");
    assert_eq!(code, 0);
    let text = out.unwrap()["content"][0]["text"].as_str().unwrap().to_string();
    let echoed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(echoed["projectPath"], json!(repo.join("src")));
    daemon.stop();
}
