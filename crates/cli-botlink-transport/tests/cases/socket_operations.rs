use super::*;

#[test]
fn the_operations_against_a_server() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("bot-cmd-ops");
    let repo = init_repo(&tmp.path.join("repo"));
    let daemon = start(&tmp.path.join("state"), env!("CARGO_PKG_VERSION"));
    let socket = daemon.socket_path.to_str().unwrap().to_string();
    let run = |args: &[&str], stdin: &str| {
        let mut all = args.to_vec();
        all.extend(["--socket", socket.as_str()]);
        bot(&ServeEnv::default(), &all, Some(&repo), stdin)
    };

    let (code, out) = run(&["ping"], "");
    assert_eq!(code, 0);
    assert_eq!(
        out.unwrap(),
        json!({"ok": true, "transport": "socket", "endpoint": socket, "toolCount": 1, "build": env!("CARGO_PKG_VERSION")})
    );

    let (code, out) = run(&["list"], "");
    assert_eq!(code, 0);
    assert_eq!(out.unwrap()["tools"][0]["name"], json!("explore"));

    let (code, out) = run(
        &[
            "call",
            "explore",
            r#"{"projectPath":"src","depth":{"n":1}}"#,
        ],
        "",
    );
    assert_eq!(code, 0);
    let text = out.unwrap()["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    let echoed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(echoed["projectPath"], json!(repo.join("src")));
    assert_eq!(echoed["args"]["depth"], json!({"n": 1}));

    let (code, out) = run(&["call", "explore"], "");
    assert_eq!(code, 0);
    assert_eq!(
        out.unwrap(),
        json!({"content": [{"type": "text", "text": MISSING_PROJECT_PATH_TEXT}]})
    );

    let (code, out) = run(
        &["call", "node", "--projectPath", repo.to_str().unwrap()],
        "",
    );
    assert_eq!((code, out.unwrap()["isError"].clone()), (2, json!(true)));

    let (code, out) = run(&["call", "nope", "--projectPath", "."], "");
    assert_eq!(code, 1);
    assert!(out.unwrap()["error"]
        .as_str()
        .unwrap()
        .contains("Unknown tool: nope"));

    let (code, out) = run(&["rpc", r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#], "");
    assert_eq!(
        (code, out),
        (0, Some(json!({"jsonrpc": "2.0", "id": 7, "result": {}})))
    );

    let (code, out) = run(
        &["rpc"],
        "{\n\"jsonrpc\": \"2.0\", \"id\": \"s\", \"method\": \"tools/list\"\n}\n",
    );
    assert_eq!(code, 0);
    assert_eq!(out.unwrap()["id"], json!("s"));

    let (code, out) = run(
        &[
            "rpc",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        ],
        "",
    );
    assert_eq!((code, out), (0, None));

    let (code, out) = run(
        &["rpc", r#"{"jsonrpc":"2.0","id":8,"method":"no/such"}"#],
        "",
    );
    assert_eq!(code, 1);
    assert_eq!(out.unwrap()["error"]["code"], json!(-32601));
    daemon.stop();
}
