use super::*;

#[test]
fn zit_a_session_on_the_recorded_port_or_a_given_url_answers_and_ends_after_the_last_frame() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("bot-http-connect");
    let daemon = start(&tmp.path, VERSION);
    let port = daemon.http_port.expect("the test server serves HTTP");
    let recorded = ServeEnv {
        state_dir: Some(tmp.path.display().to_string()),
        tools: Some("node".into()),
        ..ServeEnv::default()
    };
    let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string();
    let notification = json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string();
    for (target, env, endpoint, tools) in [
        (BotHttp::Recorded, recorded, format!("http://127.0.0.1:{port}/mcp"), vec!["node"]),
        (
            at("localhost", port, "/mcp"),
            ServeEnv::default(),
            format!("http://localhost:{port}/mcp"),
            vec!["explore"],
        ),
    ] {
        let mut transport = connect_http_transport(&target, &env, &tmp.path).unwrap();
        assert_eq!(transport.kind, "http");
        assert_eq!(transport.endpoint.as_deref(), Some(endpoint.as_str()));
        assert_eq!(transport.build.as_deref(), Some(VERSION));
        let reply = (transport.send)(&list, false).unwrap().unwrap();
        assert_eq!(names(&reply), tools, "{endpoint}");
        assert_eq!((transport.send)(&notification, true), Ok(None), "{endpoint}");
        let ended = (transport.send)(&list, true).unwrap_err();
        assert_eq!(ended, format!("the Ting server on {endpoint} answered HTTP status 404"));
    }
    daemon.stop();
}

#[test]
fn zit_no_server_at_a_given_url_or_a_wrong_path_is_a_failure() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("bot-http-fail");
    let daemon = start(&tmp.path.join("state"), VERSION);
    let port = daemon.http_port.expect("the test server serves HTTP");
    let closed = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    for (target, env, want) in [
        (
            at("127.0.0.1", closed, "/mcp"),
            ServeEnv::default(),
            format!("no Ting server answered on http://127.0.0.1:{closed}/mcp"),
        ),
        (
            at("127.0.0.1", port, "/"),
            ServeEnv::default(),
            format!("the Ting server on http://127.0.0.1:{port}/ answered HTTP status 404"),
        ),
    ] {
        let err = connect_http_transport(&target, &env, &tmp.path).err().unwrap();
        assert!(err.starts_with(&want), "{err}");
    }
    daemon.stop();
}

#[test]
fn zit_every_operation_ends_its_session_with_one_delete() {
    let tmp = TempDir::new("bot-http-delete");
    let issued = Some("s-1".to_string());
    for args in [
        vec!["ping"],
        vec!["list"],
        vec!["call", "explore"],
        vec!["rpc", r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#],
    ] {
        let (port, server) = fake_server(Some(VERSION));
        let url = format!("http://127.0.0.1:{port}/mcp");
        let mut all: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        all.extend(["--http".to_string(), url]);
        let code = botlink_command(
            &all,
            &ServeEnv::default(),
            Some(&tmp.path),
            &mut std::io::empty(),
            &mut Vec::<u8>::new(),
        );
        assert_eq!(code, 0, "{args:?}");
        TcpStream::connect(("127.0.0.1", port))
            .unwrap()
            .write_all(b"STOP / HTTP/1.1\r\n\r\n")
            .unwrap();
        assert_eq!(
            server.join().unwrap(),
            vec![
                ("POST".to_string(), None),
                ("POST".to_string(), issued.clone()),
                ("DELETE".to_string(), issued.clone()),
            ],
            "{args:?}"
        );
    }
}
