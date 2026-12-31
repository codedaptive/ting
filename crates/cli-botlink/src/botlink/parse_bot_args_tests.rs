// codechi:test zit
use super::{parse_bot_args, BotHttp, BotRequest, BotVerb, LocalHttpUrl};
use serde_json::json;
use std::path::PathBuf;
use ::shared::PROGRAM_NAME;

#[test]
fn executable_hints_use_program_name_in_botlink_usage_errors() {
    let usage = format!(
        "usage: {PROGRAM_NAME} botlink ping | list | call <tool> ['<json object>'] [--args '<json object>'] \
         [--<key> <value>]... | rpc ['<json-rpc frame>'], each with an optional --socket <socket path> or --http [<url>]"
    );
    for (args, reason) in [
        (&[][..], "botlink needs an operation."),
        (&["fetch"], "unknown botlink operation 'fetch'."),
        (&["call"], "'botlink call' needs a tool name."),
        (&["call", "--limit"], "'botlink call' needs a tool name."),
        (&["ping", "extra"], "unexpected argument 'extra' for 'botlink ping'."),
        (&["rpc", "--frame"], "unexpected argument '--frame' for 'botlink rpc'."),
    ] {
        assert_eq!(parse(args).unwrap_err(), format!("{reason} {usage}"));
    }
}

fn parse(args: &[&str]) -> Result<BotRequest, String> {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    parse_bot_args(&args)
}

#[test]
fn the_four_verbs_parse() {
    assert_eq!(parse(&["ping"]).unwrap().verb, BotVerb::Ping);
    assert_eq!(parse(&["list"]).unwrap().verb, BotVerb::List);
    assert_eq!(
        parse(&["call", "explore", r#"{"projectPath":"/r"}"#, "--limit", "2"])
            .unwrap()
            .verb,
        BotVerb::Call {
            tool: "explore".into(),
            arguments: json!({"projectPath": "/r", "limit": 2})
        }
    );
    assert_eq!(
        parse(&["rpc", r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#])
            .unwrap()
            .verb,
        BotVerb::Rpc {
            frame: Some(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.into())
        }
    );
    assert_eq!(parse(&["rpc"]).unwrap().verb, BotVerb::Rpc { frame: None });
}

#[test]
fn socket_is_taken_from_anywhere_after_the_verb() {
    // An absolute local address on each platform: a socket path, or a pipe name on Windows.
    let address = if cfg!(windows) { r"\\.\pipe\ccting-server-0123456789abcdef" } else { "/tmp/s.sock" };
    let want = Some(PathBuf::from(address));
    assert_eq!(parse(&["ping", "--socket", address]).unwrap().socket, want);
    assert_eq!(
        parse(&["list", &format!("--socket=unix:{address}")]).unwrap().socket,
        want
    );
    let call = parse(&["call", "node", "--socket", address, "--depth", "1"]).unwrap();
    assert_eq!(call.socket, want);
    assert_eq!(
        call.verb,
        BotVerb::Call {
            tool: "node".into(),
            arguments: json!({"depth": 1})
        }
    );
    assert_eq!(parse(&["ping"]).unwrap().socket, None);
}

#[test]
fn a_non_local_socket_address_is_refused() {
    let err = parse(&["ping", "--socket", "http://example.com:4242"]).unwrap_err();
    assert!(err.contains("local Unix socket"), "{err}");
    assert!(err.contains("http://example.com:4242"), "{err}");
}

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
