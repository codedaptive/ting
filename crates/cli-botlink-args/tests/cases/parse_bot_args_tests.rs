use cli_botlink_args::{parse_bot_args, BotHttp, BotRequest, BotVerb, LocalHttpUrl};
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

#[path = "http_arguments.rs"]
mod http_arguments;
