//! The `<program> botlink` command line.

use super::local_socket_address::local_socket_address;
use super::parse_call_arguments::parse_call_arguments;
use super::bot_http::BotHttp;
use super::bot_request::BotRequest;
use super::bot_verb::BotVerb;
use super::local_http_url::LocalHttpUrl;
use ::shared::PROGRAM_NAME;
use std::path::PathBuf;

/// The request `args` (after `botlink`) make, or the usage error to exit 64 with. The first token is the
/// operation (`ping`, `list`, `call`, `rpc`); after it, anywhere and at most once, comes either `--socket
/// <path>` (or `--socket=<path>`), which must name a local socket path or pipe name (`local_socket_address`), or
/// `--http [<url>]` (or `--http=<url>`), which must name the server on this machine (`LocalHttpUrl::parse`); never both
/// (`take_address`). `ping` and `list` take nothing else; `call` takes the tool name and its arguments
/// (`parse_call_arguments`); `rpc` takes at most one frame (none: read from stdin). Everything is checked here,
/// before anything connects.
pub fn parse_bot_args(args: &[String]) -> Result<BotRequest, String> {
    let usage = format!(
        "usage: {PROGRAM_NAME} botlink ping | list | call <tool> ['<json object>'] [--args '<json object>'] \
[--<key> <value>]... | rpc ['<json-rpc frame>'], each with an optional --socket <socket path> or --http [<url>]"
    );
    let Some((verb, rest)) = args.split_first() else {
        return Err(format!("botlink needs an operation. {usage}"));
    };
    let (socket, http, rest) = take_address(rest)?;
    let unexpected =
        |token: &String| format!("unexpected argument '{token}' for 'botlink {verb}'. {usage}");
    let verb = match verb.as_str() {
        "ping" | "list" => {
            if let Some(token) = rest.first() {
                return Err(unexpected(token));
            }
            if verb == "ping" {
                BotVerb::Ping
            } else {
                BotVerb::List
            }
        }
        "call" => match rest.split_first() {
            Some((tool, tokens)) if !tool.starts_with("--") => BotVerb::Call {
                tool: tool.clone(),
                arguments: parse_call_arguments(tokens)?,
            },
            _ => return Err(format!("'botlink call' needs a tool name. {usage}")),
        },
        "rpc" => match rest.as_slice() {
            [] => BotVerb::Rpc { frame: None },
            [frame] if !frame.starts_with("--") => BotVerb::Rpc {
                frame: Some(frame.clone()),
            },
            [frame] => return Err(unexpected(frame)),
            [_, extra, ..] => return Err(unexpected(extra)),
        },
        other => return Err(format!("unknown botlink operation '{other}'. {usage}")),
    };
    let (socket, http) = checked_address(socket, http)?;
    Ok(BotRequest { verb, socket, http })
}

mod address;
use address::{take_address, checked_address};
