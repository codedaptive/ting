use super::*;

#[test]
fn http_is_taken_from_anywhere_after_the_verb_with_or_without_a_url() {
    let local = |port, path: &str| {
        Some(BotHttp::Url(LocalHttpUrl {
            host: "127.0.0.1".into(),
            port,
            path: path.into(),
        }))
    };
    let frame = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let frame_with_url = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"query":"see http://x"}}"#;
    for (args, http, verb) in [
        (&["ping", "--http"][..], Some(BotHttp::Recorded), BotVerb::Ping),
        (&["list", "--http", "http://127.0.0.1:4242/mcp"], local(4242, "/mcp"), BotVerb::List),
        (
            &["ping", "--http", "HTTP://localhost:5/mcp"],
            Some(BotHttp::Url(LocalHttpUrl { host: "localhost".into(), port: 5, path: "/mcp".into() })),
            BotVerb::Ping,
        ),
        (
            &["rpc", "--http", frame_with_url],
            Some(BotHttp::Recorded),
            BotVerb::Rpc { frame: Some(frame_with_url.into()) },
        ),
        (
            &["call", "explore", "--http", r#"{"q":"http://x"}"#],
            Some(BotHttp::Recorded),
            BotVerb::Call { tool: "explore".into(), arguments: json!({"q": "http://x"}) },
        ),
        (&["ping", "--http=http://127.0.0.1:7"], local(7, "/mcp"), BotVerb::Ping),
        (
            &["rpc", "--http", frame],
            Some(BotHttp::Recorded),
            BotVerb::Rpc { frame: Some(frame.into()) },
        ),
        (
            &["rpc", frame, "--http", "http://127.0.0.1:9/mcp"],
            local(9, "/mcp"),
            BotVerb::Rpc { frame: Some(frame.into()) },
        ),
        (
            &["call", "node", "--http", "--depth", "1"],
            Some(BotHttp::Recorded),
            BotVerb::Call { tool: "node".into(), arguments: json!({"depth": 1}) },
        ),
        (&["ping"], None, BotVerb::Ping),
    ] {
        let request = parse(args).unwrap();
        assert_eq!((request.http, request.verb, request.socket), (http, verb, None), "{args:?}");
    }
}

#[test]
fn a_non_local_http_url_or_http_with_socket_is_refused() {
    for (args, part) in [
        (&["ping", "--http", "https://127.0.0.1:4242/mcp"][..], "got 'https://127.0.0.1:4242/mcp'"),
        (&["list", "--http=http://example.com/mcp"], "got 'http://example.com/mcp'"),
        (&["call", "explore", "--http", "http://[::1]:4242/mcp"], "got 'http://[::1]:4242/mcp'"),
        (&["rpc", "{}", "--http", "http://0.0.0.0:4242"], "got 'http://0.0.0.0:4242'"),
        (&["ping", "--http="], "got ''"),
        (&["ping", "--http", "--socket", "/tmp/s.sock"], "give at most one of them"),
        (&["ping", "--socket=/tmp/s.sock", "--http=http://localhost/"], "give at most one of them"),
        (&["ping", "--http", "--http"], "'--http' was given twice"),
    ] {
        let err = parse(args).unwrap_err();
        assert!(err.contains(part), "{args:?}: {err}");
    }
}

#[test]
fn usage_errors_are_reported() {
    for (args, part) in [
        (&[][..], "needs an operation"),
        (&["fetch"], "unknown botlink operation 'fetch'"),
        (&["ping", "extra"], "unexpected argument 'extra'"),
        (&["call"], "needs a tool name"),
        (&["call", "--limit"], "needs a tool name"),
        (&["call", "explore", "[1]"], "must be a JSON object"),
        (&["rpc", "{}", "{}"], "unexpected argument '{}'"),
        (&["rpc", "--frame"], "unexpected argument '--frame'"),
        (&["ping", "--socket"], "'--socket' needs a value"),
        (
            &["ping", "--socket", "/a", "--socket", "/b"],
            "'--socket' was given twice",
        ),
    ] {
        let err = parse(args).unwrap_err();
        assert!(err.contains(part), "{args:?}: {err}");
    }
}
