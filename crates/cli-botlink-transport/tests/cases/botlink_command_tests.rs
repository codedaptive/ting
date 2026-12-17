use cli_botlink_transport::botlink_command;
use crate::test_daemon::start;
use ::cli_support_server::ServeEnv;
use ::project_roots::MISSING_PROJECT_PATH_TEXT;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};
use std::io::Cursor;
use std::path::Path;

/// Runs the command in `env` with `args` and `stdin`; the exit code and stdout, which must be one JSON line or
/// empty.
fn bot(env: &ServeEnv, args: &[&str], launch_dir: Option<&Path>, stdin: &str) -> (i32, Option<Value>) {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let mut out = Vec::new();
    let mut input = Cursor::new(stdin.as_bytes().to_vec());
    let code = botlink_command(&args, env, launch_dir, &mut input, &mut out);
    let text = String::from_utf8(out).unwrap();
    if text.is_empty() {
        return (code, None);
    }
    assert_eq!(text.matches('\n').count(), 1, "{text}");
    (code, Some(serde_json::from_str(text.trim_end()).unwrap()))
}

#[test]
fn usage_errors_exit_64_with_ok_false() {
    let (code, out) = bot(&ServeEnv::default(), &["fetch"], None, "");
    assert_eq!(code, 64);
    let out = out.unwrap();
    assert_eq!(out["ok"], json!(false));
    assert!(out["error"]
        .as_str()
        .unwrap()
        .contains("unknown botlink operation"));
    let (code, out) = bot(&ServeEnv::default(), &["rpc", "[1]"], None, "");
    assert_eq!(code, 64);
    assert_eq!(
        out.unwrap()["error"],
        json!("the rpc frame is not a JSON object")
    );
}

#[test]
fn no_working_directory_or_no_server_exits_1() {
    let (code, out) = bot(&ServeEnv::default(), &["ping"], None, "");
    assert_eq!(
        (code, out.unwrap()["error"].clone()),
        (1, json!("cannot read the working directory"))
    );
    let tmp = TempDir::new("bot-cmd-none");
    let socket = tmp.path.join("nothing.sock");
    let (code, out) = bot(
        &ServeEnv::default(),
        &["ping", "--socket", socket.to_str().unwrap()],
        Some(&tmp.path),
        "",
    );
    assert_eq!(code, 1);
    assert_eq!(out.unwrap()["ok"], json!(false));
}

#[path = "socket_operations.rs"]
mod socket_operations;
#[path = "http_operations.rs"]
mod http_operations;
