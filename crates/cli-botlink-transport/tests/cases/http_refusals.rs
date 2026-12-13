use super::*;

#[test]
fn zit_a_server_of_another_version_is_refused_and_its_session_ended() {
    let tmp = TempDir::new("bot-http-other-version");
    let (port, server) = fake_server(Some("0.0.0-other"));
    let mut stdout = Vec::new();
    let code = botlink_command(
        &["ping".into(), "--http".into(), format!("http://127.0.0.1:{port}/mcp")],
        &ServeEnv::default(),
        Some(&tmp.path),
        &mut std::io::empty(),
        &mut stdout,
    );
    TcpStream::connect(("127.0.0.1", port))
        .unwrap()
        .write_all(b"STOP / HTTP/1.1\r\n\r\n")
        .unwrap();
    let seen = server.join().unwrap();
    assert_eq!(code, 1);
    assert_eq!(
        serde_json::from_slice::<Value>(&stdout).unwrap(),
        json!({"ok": false, "error": format!("the Ting server on http://127.0.0.1:{port}/mcp runs version 0.0.0-other, not {VERSION}")})
    );
    assert_eq!(seen, vec![("POST".to_string(), None), ("DELETE".to_string(), Some("s-1".to_string()))]);
}

#[test]
fn zit_a_connect_that_fails_after_the_session_id_ends_that_session() {
    let tmp = TempDir::new("bot-http-bad-init");
    let (port, server) = fake_server(None);
    let err = connect_http_transport(&at("127.0.0.1", port, "/mcp"), &ServeEnv::default(), &tmp.path)
        .err()
        .unwrap();
    assert_eq!(err, format!("the Ting server's reply on http://127.0.0.1:{port}/mcp is not JSON"));
    TcpStream::connect(("127.0.0.1", port))
        .unwrap()
        .write_all(b"STOP / HTTP/1.1\r\n\r\n")
        .unwrap();
    assert_eq!(
        server.join().unwrap(),
        vec![("POST".to_string(), None), ("DELETE".to_string(), Some("s-1".to_string()))]
    );
}
