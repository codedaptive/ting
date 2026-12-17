use crate::test_daemon::start;
use cli_botlink_transport::{botlink_command, connect_http_transport};
use cli_botlink_args::{BotHttp, LocalHttpUrl};
use ::cli_support_server::ServeEnv;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn names(reply: &Value) -> Vec<&str> {
    reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect()
}

fn at(host: &str, port: u16, path: &str) -> BotHttp {
    BotHttp::Url(LocalHttpUrl {
        host: host.into(),
        port,
        path: path.into(),
    })
}

/// A fake MCP HTTP server on a free port of 127.0.0.1. It answers every request 200 with session id `s-1`.
/// The initialize POST gets serverInfo with the given version, or `not json` if no version is given.
/// Other POSTs get empty tools and content; DELETE gets no body. Records requests until a STOP request.
fn fake_server(initialize_version: Option<&'static str>) -> (u16, JoinHandle<Vec<(String, Option<String>)>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let method = line.split(' ').next().unwrap().to_string();
            if method == "STOP" {
                break;
            }
            let (mut session, mut length) = (None, 0);
            loop {
                let mut field = String::new();
                reader.read_line(&mut field).unwrap();
                let Some((name, value)) = field.trim_end().split_once(':') else {
                    break;
                };
                if name.eq_ignore_ascii_case("Mcp-Session-Id") {
                    session = Some(value.trim().to_string());
                } else if name.eq_ignore_ascii_case("Content-Length") {
                    length = value.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let reply = match method.as_str() {
                "DELETE" => String::new(),
                _ if session.is_none() => match initialize_version {
                    None => "not json".to_string(),
                    Some(version) => {
                        let frame: Value = serde_json::from_slice(&body).unwrap();
                        json!({"jsonrpc": "2.0", "id": frame["id"], "result": {"tools": [], "content": [], "serverInfo": {"name": "ccting", "version": version}}}).to_string()
                    }
                },
                _ => {
                    let frame: Value = serde_json::from_slice(&body).unwrap();
                    json!({"jsonrpc": "2.0", "id": frame["id"], "result": {"tools": [], "content": []}}).to_string()
                }
            };
            write!(stream, "HTTP/1.1 200 OK\r\nMcp-Session-Id: s-1\r\nContent-Length: {}\r\n\r\n{reply}", reply.len())
                .unwrap();
            seen.push((method, session));
        }
        seen
    });
    (port, server)
}

#[path = "http_sessions.rs"]
mod http_sessions;
#[path = "http_refusals.rs"]
mod http_refusals;
